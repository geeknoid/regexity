//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "(\\?|&)(?:(?:worker|sharedworker|inline|url)=?(?:&|$))+",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\?|&)(?:(?:worker|sharedworker|inline|url)=?(?:&|$))+",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(normal|italic|initial|inherit|unset|(oblique( -?[0-9]?[0-9]deg)?))$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(normal|italic|initial|inherit|unset|(oblique( -?[0-9]?[0-9]deg)?))$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[A-Za-z_$][A-Za-z0-9_$]*(\\.[A-Za-z_$][A-Za-z0-9_$]*)*$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^[A-Za-z_$][A-Za-z0-9_$]*(\\.[A-Za-z_$][A-Za-z0-9_$]*)*$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(\\\\?[*_])+", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(\\\\?[*_])+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(\\r?\\n)+", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(\\r?\\n)+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(\\.\\.?\\/)+", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(\\.\\.?\\/)+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[0-9]+(([KMGT]i)?B)?$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9]+(([KMGT]i)?B)?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([a-z]+:)?\\/\\/", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([a-z]+:)?\\/\\/", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^((@yarnpkg\\/)?plugin-)?", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^((@yarnpkg\\/)?plugin-)?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(@[a-z0-9-~][a-z0-9-._~]*\\/)?[a-z0-9-~][a-z0-9-._~]*$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(@[a-z0-9-~][a-z0-9-._~]*\\/)?[a-z0-9-~][a-z0-9-._~]*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(https?:)?\\/\\/", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(https?:)?\\/\\/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(inline-|hidden-|eval-)?(nosources-)?(cheap-(module-)?)?source-map(-debugids)?$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(inline-|hidden-|eval-)?(nosources-)?(cheap-(module-)?)?source-map(-debugids)?$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(?:[a-z]+:)?\\/\\/", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(?:[a-z]+:)?\\/\\/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(?:[a-z+]+:)?\\/\\/", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(?:[a-z+]+:)?\\/\\/", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?:-[a-z]+-)?keyframes$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?:-[a-z]+-)?keyframes$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(?:https?:)?\\/\\/", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(?:https?:)?\\/\\/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[-+]?0*(?:\\.0*)?$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[-+]?0*(?:\\.0*)?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[+-]?0(?:\\.0*)?$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[+-]?0(?:\\.0*)?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[+-]?0(?:\\.0*)?%?$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[+-]?0(?:\\.0*)?%?$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\+?1(?:\\.0*)?$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\+?1(?:\\.0*)?$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^-?(?:[0-9]+|[0-9]*\\.[0-9]+)(?:[eE][+-]?[0-9]+)?$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^-?(?:[0-9]+|[0-9]*\\.[0-9]+)(?:[eE][+-]?[0-9]+)?$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^100(?:\\.0+)?%$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^100(?:\\.0+)?%$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:::|(?:0{1,4}:){1,4}:|(?:0{1,4}:){5})ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:::|(?:0{1,4}:){1,4}:|(?:0{1,4}:){5})ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:file|link|workspace):(?:\\/*([~./]))?",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?:file|link|workspace):(?:\\/*([~./]))?",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(?:\\r?\\n)+$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(?:\\r?\\n)+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:-?>)+|<!--|-->|--!>|<!-$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(?:-?>)+|<!--|-->|--!>|<!-$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
static ENTRIES: [support::Entry; 26usize] = [
    support::Entry {
        local: 0usize,
        index: 2643usize,
        id: "a245717a4132bfbb",
        pattern: "(\\?|&)(?:(?:worker|sharedworker|inline|url)=?(?:&|$))+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/worker.ts",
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
        index: 10235usize,
        id: "2dcc48206a1ab8fa",
        pattern: "^(normal|italic|initial|inherit|unset|(oblique( -?[0-9]?[0-9]deg)?))$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/src/helpers/helpers.options.ts",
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
        index: 11211usize,
        id: "601569093e4e3336",
        pattern: "^[A-Za-z_$][A-Za-z0-9_$]*(\\.[A-Za-z_$][A-Za-z0-9_$]*)*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/schemas/plugins/container/ContainerPlugin.check.js",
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
        index: 9941usize,
        id: "24983983b7e71049",
        pattern: "^(\\\\?[*_])+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/word.js",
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
        index: 10023usize,
        id: "73e5621cf6d9b728",
        pattern: "^(\\r?\\n)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 9897usize,
        id: "24284f30620622b5",
        pattern: "^(\\.\\.?\\/)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ids/IdHelpers.js",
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
        index: 11046usize,
        id: "3ffab8cc224c515e",
        pattern: "^[0-9]+(([KMGT]i)?B)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/client.ts",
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
        index: 9865usize,
        id: "c1087f490ebaf8c2",
        pattern: "^([a-z]+:)?\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 8793usize,
        id: "c135f13beb1dea8a",
        pattern: "^((@yarnpkg\\/)?plugin-)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/plugin/import.ts",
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
        index: 9523usize,
        id: "cdc78797b8eba3d8",
        pattern: "^(@[a-z0-9-~][a-z0-9-._~]*\\/)?[a-z0-9-~][a-z0-9-._~]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/cli.ts",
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
        index: 10172usize,
        id: "1e1e02b7ce462491",
        pattern: "^(https?:)?\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/LoaderUtils.js",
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
        index: 10204usize,
        id: "2abb4a96148bde52",
        pattern: "^(inline-|hidden-|eval-)?(nosources-)?(cheap-(module-)?)?source-map(-debugids)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/schemas/WebpackOptions.check.js",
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
        index: 9158usize,
        id: "0f8b0cdc114215d1",
        pattern: "^(?:[a-z]+:)?\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 9153usize,
        id: "36d174685fe9fbb8",
        pattern: "^(?:[a-z+]+:)?\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/client/dev-toolbar/apps/audit/rules/perf.ts",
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
        index: 9049usize,
        id: "b3bad5d3438206ca",
        pattern: "^(?:-[a-z]+-)?keyframes$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9278usize,
        id: "8add71746202048a",
        pattern: "^(?:https?:)?\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/getOptionsFromRootManifest.ts",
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
        index: 10989usize,
        id: "534c9bab6a9c0d8b",
        pattern: "^[-+]?0*(?:\\.0*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10968usize,
        id: "c3f9a4cf9054fb61",
        pattern: "^[+-]?0(?:\\.0*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10969usize,
        id: "cefe13e36a095ba5",
        pattern: "^[+-]?0(?:\\.0*)?%?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 11765usize,
        id: "1d2d06dd83a90fd7",
        pattern: "^\\+?1(?:\\.0*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10338usize,
        id: "e2f35047aa740a92",
        pattern: "^-?(?:[0-9]+|[0-9]*\\.[0-9]+)(?:[eE][+-]?[0-9]+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 10512usize,
        id: "878096bed4b06b33",
        pattern: "^100(?:\\.0+)?%$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9072usize,
        id: "9662953ad327d3bd",
        pattern: "^(?:::|(?:0{1,4}:){1,4}:|(?:0{1,4}:){5})ffff:([0-9a-f]{1,4}):([0-9a-f]{1,4})$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 9263usize,
        id: "ffd688893cbd6278",
        pattern: "^(?:file|link|workspace):(?:\\/*([~./]))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/local-resolver/src/parseBareSpecifier.ts",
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
        index: 1006usize,
        id: "38f490d347a10fd9",
        pattern: "(?:\\r?\\n)+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/eol-last.js",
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
        index: 9048usize,
        id: "1d181d18da097bb0",
        pattern: "^(?:-?>)+|<!--|-->|--!>|<!-$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/escapeHtml.ts",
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
];
mod measurements {
    use super::*;
    fn setup_rust_a245717a4132bfbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A245717A4132BFBB,
        GROUP_NAME,
        "count_rust_worker_sharedworker_inline_u_a245717a4132bfbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a245717a4132bfbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a245717a4132bfbb)]
    fn rust_a245717a4132bfbb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a245717a4132bfbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a245717a4132bfbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A245717A4132BFBB,
        GROUP_NAME,
        "count_rust_worker_sharedworker_inline_u_a245717a4132bfbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a245717a4132bfbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a245717a4132bfbb)]
    fn reference_a245717a4132bfbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a245717a4132bfbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dcc48206a1ab8fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DCC48206A1AB8FA,
        GROUP_NAME,
        "count_rust_normal_italic_initial_inheri_2dcc48206a1ab8fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dcc48206a1ab8fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dcc48206a1ab8fa)]
    fn rust_2dcc48206a1ab8fa(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dcc48206a1ab8fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dcc48206a1ab8fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DCC48206A1AB8FA,
        GROUP_NAME,
        "count_rust_normal_italic_initial_inheri_2dcc48206a1ab8fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dcc48206a1ab8fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dcc48206a1ab8fa)]
    fn reference_2dcc48206a1ab8fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dcc48206a1ab8fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_601569093e4e3336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_601569093E4E3336,
        GROUP_NAME,
        "count_rust_a_za_z_a_601569093e4e3336"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_601569093e4e3336)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_601569093e4e3336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_601569093e4e3336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_601569093e4e3336)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_601569093e4e3336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_601569093e4e3336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_601569093e4e3336)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_601569093e4e3336)]
    #[bench::space_run(args = (8usize), setup = setup_rust_601569093e4e3336)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_601569093e4e3336)]
    #[bench::alternating(args = (10usize), setup = setup_rust_601569093e4e3336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_601569093e4e3336)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_601569093e4e3336)]
    fn rust_601569093e4e3336(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_601569093e4e3336"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_601569093e4e3336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_601569093E4E3336,
        GROUP_NAME,
        "count_rust_a_za_z_a_601569093e4e3336"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_601569093e4e3336)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_601569093e4e3336)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_601569093e4e3336)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_601569093e4e3336)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_601569093e4e3336)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_601569093e4e3336)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_601569093e4e3336)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_601569093e4e3336)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_601569093e4e3336)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_601569093e4e3336)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_601569093e4e3336)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_601569093e4e3336)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_601569093e4e3336)]
    fn reference_601569093e4e3336(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_601569093e4e3336"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24983983b7e71049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24983983B7E71049,
        GROUP_NAME,
        "count_rust_pattern_24983983b7e71049"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24983983b7e71049)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24983983b7e71049)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24983983b7e71049)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24983983b7e71049)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24983983b7e71049)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24983983b7e71049)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24983983b7e71049)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24983983b7e71049)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24983983b7e71049)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24983983b7e71049)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24983983b7e71049)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24983983b7e71049)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24983983b7e71049)]
    fn rust_24983983b7e71049(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24983983b7e71049"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24983983b7e71049(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24983983B7E71049,
        GROUP_NAME,
        "count_rust_pattern_24983983b7e71049"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24983983b7e71049)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24983983b7e71049)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24983983b7e71049)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24983983b7e71049)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24983983b7e71049)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24983983b7e71049)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24983983b7e71049)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24983983b7e71049)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24983983b7e71049)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24983983b7e71049)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24983983b7e71049)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24983983b7e71049)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24983983b7e71049)]
    fn reference_24983983b7e71049(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24983983b7e71049"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73e5621cf6d9b728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_73E5621CF6D9B728, GROUP_NAME, "count_rust_r_n_73e5621cf6d9b728")]
    #[bench::empty(args = (0usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73e5621cf6d9b728)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73e5621cf6d9b728)]
    fn rust_73e5621cf6d9b728(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73e5621cf6d9b728"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73e5621cf6d9b728(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73E5621CF6D9B728,
        GROUP_NAME,
        "count_rust_r_n_73e5621cf6d9b728"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73e5621cf6d9b728)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73e5621cf6d9b728)]
    fn reference_73e5621cf6d9b728(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73e5621cf6d9b728"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24284f30620622b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24284F30620622B5,
        GROUP_NAME,
        "count_rust_pattern_24284f30620622b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24284f30620622b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24284f30620622b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24284f30620622b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24284f30620622b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24284f30620622b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24284f30620622b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24284f30620622b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24284f30620622b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24284f30620622b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24284f30620622b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24284f30620622b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24284f30620622b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24284f30620622b5)]
    fn rust_24284f30620622b5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24284f30620622b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24284f30620622b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24284F30620622B5,
        GROUP_NAME,
        "count_rust_pattern_24284f30620622b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24284f30620622b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24284f30620622b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24284f30620622b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24284f30620622b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24284f30620622b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24284f30620622b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24284f30620622b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24284f30620622b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24284f30620622b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24284f30620622b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24284f30620622b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24284f30620622b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24284f30620622b5)]
    fn reference_24284f30620622b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24284f30620622b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ffab8cc224c515e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FFAB8CC224C515E,
        GROUP_NAME,
        "count_rust_0_9_kmgt_i_3ffab8cc224c515e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ffab8cc224c515e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ffab8cc224c515e)]
    fn rust_3ffab8cc224c515e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ffab8cc224c515e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ffab8cc224c515e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FFAB8CC224C515E,
        GROUP_NAME,
        "count_rust_0_9_kmgt_i_3ffab8cc224c515e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ffab8cc224c515e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ffab8cc224c515e)]
    fn reference_3ffab8cc224c515e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ffab8cc224c515e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1087f490ebaf8c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1087F490EBAF8C2, GROUP_NAME, "count_rust_a_z_c1087f490ebaf8c2")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1087f490ebaf8c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1087f490ebaf8c2)]
    fn rust_c1087f490ebaf8c2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1087f490ebaf8c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1087f490ebaf8c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1087F490EBAF8C2,
        GROUP_NAME,
        "count_rust_a_z_c1087f490ebaf8c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1087f490ebaf8c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1087f490ebaf8c2)]
    fn reference_c1087f490ebaf8c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1087f490ebaf8c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c135f13beb1dea8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C135F13BEB1DEA8A,
        GROUP_NAME,
        "count_rust_yarnpkg_plugin_c135f13beb1dea8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c135f13beb1dea8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c135f13beb1dea8a)]
    fn rust_c135f13beb1dea8a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c135f13beb1dea8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c135f13beb1dea8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C135F13BEB1DEA8A,
        GROUP_NAME,
        "count_rust_yarnpkg_plugin_c135f13beb1dea8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c135f13beb1dea8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c135f13beb1dea8a)]
    fn reference_c135f13beb1dea8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c135f13beb1dea8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdc78797b8eba3d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDC78797B8EBA3D8,
        GROUP_NAME,
        "count_rust_a_z0_9_a_cdc78797b8eba3d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdc78797b8eba3d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdc78797b8eba3d8)]
    fn rust_cdc78797b8eba3d8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdc78797b8eba3d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdc78797b8eba3d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDC78797B8EBA3D8,
        GROUP_NAME,
        "count_rust_a_z0_9_a_cdc78797b8eba3d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdc78797b8eba3d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdc78797b8eba3d8)]
    fn reference_cdc78797b8eba3d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdc78797b8eba3d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e1e02b7ce462491(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1E1E02B7CE462491, GROUP_NAME, "count_rust_https_1e1e02b7ce462491")]
    #[bench::empty(args = (0usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e1e02b7ce462491)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e1e02b7ce462491)]
    fn rust_1e1e02b7ce462491(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e1e02b7ce462491"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e1e02b7ce462491(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E1E02B7CE462491,
        GROUP_NAME,
        "count_rust_https_1e1e02b7ce462491"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e1e02b7ce462491)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e1e02b7ce462491)]
    fn reference_1e1e02b7ce462491(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e1e02b7ce462491"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2abb4a96148bde52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2ABB4A96148BDE52,
        GROUP_NAME,
        "count_rust_inline_hidden_eval_nosources_2abb4a96148bde52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2abb4a96148bde52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2abb4a96148bde52)]
    fn rust_2abb4a96148bde52(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2abb4a96148bde52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2abb4a96148bde52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2ABB4A96148BDE52,
        GROUP_NAME,
        "count_rust_inline_hidden_eval_nosources_2abb4a96148bde52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2abb4a96148bde52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2abb4a96148bde52)]
    fn reference_2abb4a96148bde52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2abb4a96148bde52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f8b0cdc114215d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0F8B0CDC114215D1, GROUP_NAME, "count_rust_a_z_0f8b0cdc114215d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f8b0cdc114215d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f8b0cdc114215d1)]
    fn rust_0f8b0cdc114215d1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f8b0cdc114215d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f8b0cdc114215d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F8B0CDC114215D1,
        GROUP_NAME,
        "count_rust_a_z_0f8b0cdc114215d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f8b0cdc114215d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f8b0cdc114215d1)]
    fn reference_0f8b0cdc114215d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f8b0cdc114215d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36d174685fe9fbb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_36D174685FE9FBB8, GROUP_NAME, "count_rust_a_z_36d174685fe9fbb8")]
    #[bench::empty(args = (0usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36d174685fe9fbb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36d174685fe9fbb8)]
    fn rust_36d174685fe9fbb8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36d174685fe9fbb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36d174685fe9fbb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36D174685FE9FBB8,
        GROUP_NAME,
        "count_rust_a_z_36d174685fe9fbb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36d174685fe9fbb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36d174685fe9fbb8)]
    fn reference_36d174685fe9fbb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36d174685fe9fbb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3bad5d3438206ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3BAD5D3438206CA,
        GROUP_NAME,
        "count_rust_a_z_keyframes_b3bad5d3438206ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3bad5d3438206ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3bad5d3438206ca)]
    fn rust_b3bad5d3438206ca(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3bad5d3438206ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3bad5d3438206ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3BAD5D3438206CA,
        GROUP_NAME,
        "count_rust_a_z_keyframes_b3bad5d3438206ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3bad5d3438206ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3bad5d3438206ca)]
    fn reference_b3bad5d3438206ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3bad5d3438206ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8add71746202048a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8ADD71746202048A, GROUP_NAME, "count_rust_https_8add71746202048a")]
    #[bench::empty(args = (0usize), setup = setup_rust_8add71746202048a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8add71746202048a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8add71746202048a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8add71746202048a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8add71746202048a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8add71746202048a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8add71746202048a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8add71746202048a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8add71746202048a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8add71746202048a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8add71746202048a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8add71746202048a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8add71746202048a)]
    fn rust_8add71746202048a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8add71746202048a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8add71746202048a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ADD71746202048A,
        GROUP_NAME,
        "count_rust_https_8add71746202048a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8add71746202048a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8add71746202048a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8add71746202048a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8add71746202048a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8add71746202048a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8add71746202048a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8add71746202048a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8add71746202048a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8add71746202048a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8add71746202048a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8add71746202048a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8add71746202048a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8add71746202048a)]
    fn reference_8add71746202048a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8add71746202048a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_534c9bab6a9c0d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_534C9BAB6A9C0D8B, GROUP_NAME, "count_rust_0_0_534c9bab6a9c0d8b")]
    #[bench::empty(args = (0usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_534c9bab6a9c0d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_534c9bab6a9c0d8b)]
    fn rust_534c9bab6a9c0d8b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_534c9bab6a9c0d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_534c9bab6a9c0d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_534C9BAB6A9C0D8B,
        GROUP_NAME,
        "count_rust_0_0_534c9bab6a9c0d8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_534c9bab6a9c0d8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_534c9bab6a9c0d8b)]
    fn reference_534c9bab6a9c0d8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_534c9bab6a9c0d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3f9a4cf9054fb61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C3F9A4CF9054FB61, GROUP_NAME, "count_rust_0_0_c3f9a4cf9054fb61")]
    #[bench::empty(args = (0usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3f9a4cf9054fb61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3f9a4cf9054fb61)]
    fn rust_c3f9a4cf9054fb61(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3f9a4cf9054fb61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3f9a4cf9054fb61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3F9A4CF9054FB61,
        GROUP_NAME,
        "count_rust_0_0_c3f9a4cf9054fb61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3f9a4cf9054fb61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3f9a4cf9054fb61)]
    fn reference_c3f9a4cf9054fb61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3f9a4cf9054fb61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cefe13e36a095ba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CEFE13E36A095BA5, GROUP_NAME, "count_rust_0_0_cefe13e36a095ba5")]
    #[bench::empty(args = (0usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cefe13e36a095ba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cefe13e36a095ba5)]
    fn rust_cefe13e36a095ba5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cefe13e36a095ba5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cefe13e36a095ba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEFE13E36A095BA5,
        GROUP_NAME,
        "count_rust_0_0_cefe13e36a095ba5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cefe13e36a095ba5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cefe13e36a095ba5)]
    fn reference_cefe13e36a095ba5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cefe13e36a095ba5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d2d06dd83a90fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D2D06DD83A90FD7, GROUP_NAME, "count_rust_1_0_1d2d06dd83a90fd7")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d2d06dd83a90fd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d2d06dd83a90fd7)]
    fn rust_1d2d06dd83a90fd7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d2d06dd83a90fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d2d06dd83a90fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D2D06DD83A90FD7,
        GROUP_NAME,
        "count_rust_1_0_1d2d06dd83a90fd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d2d06dd83a90fd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d2d06dd83a90fd7)]
    fn reference_1d2d06dd83a90fd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d2d06dd83a90fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2f35047aa740a92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2F35047AA740A92,
        GROUP_NAME,
        "count_rust_0_9_0_9_e2f35047aa740a92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2f35047aa740a92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2f35047aa740a92)]
    fn rust_e2f35047aa740a92(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2f35047aa740a92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2f35047aa740a92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2F35047AA740A92,
        GROUP_NAME,
        "count_rust_0_9_0_9_e2f35047aa740a92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2f35047aa740a92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2f35047aa740a92)]
    fn reference_e2f35047aa740a92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2f35047aa740a92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_878096bed4b06b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_878096BED4B06B33, GROUP_NAME, "count_rust_100_0_878096bed4b06b33")]
    #[bench::empty(args = (0usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_878096bed4b06b33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_878096bed4b06b33)]
    fn rust_878096bed4b06b33(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_878096bed4b06b33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_878096bed4b06b33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_878096BED4B06B33,
        GROUP_NAME,
        "count_rust_100_0_878096bed4b06b33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_878096bed4b06b33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_878096bed4b06b33)]
    fn reference_878096bed4b06b33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_878096bed4b06b33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9662953ad327d3bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9662953AD327D3BD,
        GROUP_NAME,
        "count_rust_0_1_4_1_9662953ad327d3bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9662953ad327d3bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9662953ad327d3bd)]
    fn rust_9662953ad327d3bd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9662953ad327d3bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9662953ad327d3bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9662953AD327D3BD,
        GROUP_NAME,
        "count_rust_0_1_4_1_9662953ad327d3bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9662953ad327d3bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9662953ad327d3bd)]
    fn reference_9662953ad327d3bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9662953ad327d3bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffd688893cbd6278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFD688893CBD6278,
        GROUP_NAME,
        "count_rust_file_link_workspace_ffd688893cbd6278"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffd688893cbd6278)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffd688893cbd6278)]
    fn rust_ffd688893cbd6278(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffd688893cbd6278"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffd688893cbd6278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFD688893CBD6278,
        GROUP_NAME,
        "count_rust_file_link_workspace_ffd688893cbd6278"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffd688893cbd6278)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffd688893cbd6278)]
    fn reference_ffd688893cbd6278(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffd688893cbd6278"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38f490d347a10fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_38F490D347A10FD9, GROUP_NAME, "count_rust_r_n_38f490d347a10fd9")]
    #[bench::empty(args = (0usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38f490d347a10fd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38f490d347a10fd9)]
    fn rust_38f490d347a10fd9(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38f490d347a10fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38f490d347a10fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38F490D347A10FD9,
        GROUP_NAME,
        "count_rust_r_n_38f490d347a10fd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38f490d347a10fd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38f490d347a10fd9)]
    fn reference_38f490d347a10fd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38f490d347a10fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d181d18da097bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D181D18DA097BB0,
        GROUP_NAME,
        "count_rust_pattern_1d181d18da097bb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d181d18da097bb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d181d18da097bb0)]
    fn rust_1d181d18da097bb0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d181d18da097bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d181d18da097bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D181D18DA097BB0,
        GROUP_NAME,
        "count_rust_pattern_1d181d18da097bb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d181d18da097bb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d181d18da097bb0)]
    fn reference_1d181d18da097bb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d181d18da097bb0"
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
                criterion::BenchmarkId::new(RUST_A245717A4132BFBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a245717a4132bfbb(regime);
                    bencher.iter(|| rust_a245717a4132bfbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A245717A4132BFBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a245717a4132bfbb(regime);
                    bencher.iter(|| reference_a245717a4132bfbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DCC48206A1AB8FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dcc48206a1ab8fa(regime);
                    bencher.iter(|| rust_2dcc48206a1ab8fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DCC48206A1AB8FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dcc48206a1ab8fa(regime);
                    bencher.iter(|| reference_2dcc48206a1ab8fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_601569093E4E3336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_601569093e4e3336(regime);
                    bencher.iter(|| rust_601569093e4e3336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_601569093E4E3336.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_601569093e4e3336(regime);
                    bencher.iter(|| reference_601569093e4e3336(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24983983B7E71049.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24983983b7e71049(regime);
                    bencher.iter(|| rust_24983983b7e71049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24983983B7E71049.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24983983b7e71049(regime);
                    bencher.iter(|| reference_24983983b7e71049(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73E5621CF6D9B728.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73e5621cf6d9b728(regime);
                    bencher.iter(|| rust_73e5621cf6d9b728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73E5621CF6D9B728.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73e5621cf6d9b728(regime);
                    bencher.iter(|| reference_73e5621cf6d9b728(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24284F30620622B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24284f30620622b5(regime);
                    bencher.iter(|| rust_24284f30620622b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24284F30620622B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24284f30620622b5(regime);
                    bencher.iter(|| reference_24284f30620622b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FFAB8CC224C515E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ffab8cc224c515e(regime);
                    bencher.iter(|| rust_3ffab8cc224c515e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FFAB8CC224C515E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ffab8cc224c515e(regime);
                    bencher.iter(|| reference_3ffab8cc224c515e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1087F490EBAF8C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1087f490ebaf8c2(regime);
                    bencher.iter(|| rust_c1087f490ebaf8c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1087F490EBAF8C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1087f490ebaf8c2(regime);
                    bencher.iter(|| reference_c1087f490ebaf8c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C135F13BEB1DEA8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c135f13beb1dea8a(regime);
                    bencher.iter(|| rust_c135f13beb1dea8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C135F13BEB1DEA8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c135f13beb1dea8a(regime);
                    bencher.iter(|| reference_c135f13beb1dea8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDC78797B8EBA3D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdc78797b8eba3d8(regime);
                    bencher.iter(|| rust_cdc78797b8eba3d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDC78797B8EBA3D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdc78797b8eba3d8(regime);
                    bencher.iter(|| reference_cdc78797b8eba3d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E1E02B7CE462491.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e1e02b7ce462491(regime);
                    bencher.iter(|| rust_1e1e02b7ce462491(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E1E02B7CE462491.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e1e02b7ce462491(regime);
                    bencher.iter(|| reference_1e1e02b7ce462491(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2ABB4A96148BDE52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2abb4a96148bde52(regime);
                    bencher.iter(|| rust_2abb4a96148bde52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2ABB4A96148BDE52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2abb4a96148bde52(regime);
                    bencher.iter(|| reference_2abb4a96148bde52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F8B0CDC114215D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f8b0cdc114215d1(regime);
                    bencher.iter(|| rust_0f8b0cdc114215d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F8B0CDC114215D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f8b0cdc114215d1(regime);
                    bencher.iter(|| reference_0f8b0cdc114215d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36D174685FE9FBB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36d174685fe9fbb8(regime);
                    bencher.iter(|| rust_36d174685fe9fbb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36D174685FE9FBB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36d174685fe9fbb8(regime);
                    bencher.iter(|| reference_36d174685fe9fbb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3BAD5D3438206CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3bad5d3438206ca(regime);
                    bencher.iter(|| rust_b3bad5d3438206ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3BAD5D3438206CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3bad5d3438206ca(regime);
                    bencher.iter(|| reference_b3bad5d3438206ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ADD71746202048A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8add71746202048a(regime);
                    bencher.iter(|| rust_8add71746202048a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ADD71746202048A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8add71746202048a(regime);
                    bencher.iter(|| reference_8add71746202048a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_534C9BAB6A9C0D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_534c9bab6a9c0d8b(regime);
                    bencher.iter(|| rust_534c9bab6a9c0d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_534C9BAB6A9C0D8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_534c9bab6a9c0d8b(regime);
                    bencher.iter(|| reference_534c9bab6a9c0d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3F9A4CF9054FB61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3f9a4cf9054fb61(regime);
                    bencher.iter(|| rust_c3f9a4cf9054fb61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3F9A4CF9054FB61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3f9a4cf9054fb61(regime);
                    bencher.iter(|| reference_c3f9a4cf9054fb61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEFE13E36A095BA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cefe13e36a095ba5(regime);
                    bencher.iter(|| rust_cefe13e36a095ba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEFE13E36A095BA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cefe13e36a095ba5(regime);
                    bencher.iter(|| reference_cefe13e36a095ba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D2D06DD83A90FD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d2d06dd83a90fd7(regime);
                    bencher.iter(|| rust_1d2d06dd83a90fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D2D06DD83A90FD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d2d06dd83a90fd7(regime);
                    bencher.iter(|| reference_1d2d06dd83a90fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2F35047AA740A92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2f35047aa740a92(regime);
                    bencher.iter(|| rust_e2f35047aa740a92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2F35047AA740A92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2f35047aa740a92(regime);
                    bencher.iter(|| reference_e2f35047aa740a92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_878096BED4B06B33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_878096bed4b06b33(regime);
                    bencher.iter(|| rust_878096bed4b06b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_878096BED4B06B33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_878096bed4b06b33(regime);
                    bencher.iter(|| reference_878096bed4b06b33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9662953AD327D3BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9662953ad327d3bd(regime);
                    bencher.iter(|| rust_9662953ad327d3bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9662953AD327D3BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9662953ad327d3bd(regime);
                    bencher.iter(|| reference_9662953ad327d3bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFD688893CBD6278.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffd688893cbd6278(regime);
                    bencher.iter(|| rust_ffd688893cbd6278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFD688893CBD6278.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffd688893cbd6278(regime);
                    bencher.iter(|| reference_ffd688893cbd6278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38F490D347A10FD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38f490d347a10fd9(regime);
                    bencher.iter(|| rust_38f490d347a10fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38F490D347A10FD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38f490d347a10fd9(regime);
                    bencher.iter(|| reference_38f490d347a10fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D181D18DA097BB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d181d18da097bb0(regime);
                    bencher.iter(|| rust_1d181d18da097bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D181D18DA097BB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d181d18da097bb0(regime);
                    bencher.iter(|| reference_1d181d18da097bb0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A245717A4132BFBB , REFERENCE_A245717A4132BFBB , RUST_2DCC48206A1AB8FA , REFERENCE_2DCC48206A1AB8FA , RUST_601569093E4E3336 , REFERENCE_601569093E4E3336 , RUST_24983983B7E71049 , REFERENCE_24983983B7E71049 , RUST_73E5621CF6D9B728 , REFERENCE_73E5621CF6D9B728 , RUST_24284F30620622B5 , REFERENCE_24284F30620622B5 , RUST_3FFAB8CC224C515E , REFERENCE_3FFAB8CC224C515E , RUST_C1087F490EBAF8C2 , REFERENCE_C1087F490EBAF8C2 , RUST_C135F13BEB1DEA8A , REFERENCE_C135F13BEB1DEA8A , RUST_CDC78797B8EBA3D8 , REFERENCE_CDC78797B8EBA3D8 , RUST_1E1E02B7CE462491 , REFERENCE_1E1E02B7CE462491 , RUST_2ABB4A96148BDE52 , REFERENCE_2ABB4A96148BDE52 , RUST_0F8B0CDC114215D1 , REFERENCE_0F8B0CDC114215D1 , RUST_36D174685FE9FBB8 , REFERENCE_36D174685FE9FBB8 , RUST_B3BAD5D3438206CA , REFERENCE_B3BAD5D3438206CA , RUST_8ADD71746202048A , REFERENCE_8ADD71746202048A , RUST_534C9BAB6A9C0D8B , REFERENCE_534C9BAB6A9C0D8B , RUST_C3F9A4CF9054FB61 , REFERENCE_C3F9A4CF9054FB61 , RUST_CEFE13E36A095BA5 , REFERENCE_CEFE13E36A095BA5 , RUST_1D2D06DD83A90FD7 , REFERENCE_1D2D06DD83A90FD7 , RUST_E2F35047AA740A92 , REFERENCE_E2F35047AA740A92 , RUST_878096BED4B06B33 , REFERENCE_878096BED4B06B33 , RUST_9662953AD327D3BD , REFERENCE_9662953AD327D3BD , RUST_FFD688893CBD6278 , REFERENCE_FFD688893CBD6278 , RUST_38F490D347A10FD9 , REFERENCE_38F490D347A10FD9 , RUST_1D181D18DA097BB0 , REFERENCE_1D181D18DA097BB0] , } , } ,);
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
