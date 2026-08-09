//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_000";
regexity::regex!(Native0, "(^\\s+)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(^\\s+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(^\\s*at .*?\\(?)([^()]+)(:\\d+:\\d+\\)?.*$)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(^\\s*at .*?\\(?)([^()]+)(:\\d+:\\d+\\)?.*$)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(^https?:\\/\\/[^\\/]+).*", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(^https?:\\/\\/[^\\/]+).*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(.*Edg\\/)(.*?)$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(.*Edg\\/)(.*?)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "([^(]+)$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "([^(]+)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(.+)\\[([^\\]]+)\\]\\.?(.*)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(.+)\\[([^\\]]+)\\]\\.?(.*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(.+)\\.trace$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(.+)\\.trace$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([^/\\\\]+)\\.\\w+$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([^/\\\\]+)\\.\\w+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(.*?)([^\\d.-]+)$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(.*?)([^\\d.-]+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(\\s*)(!default).*$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(\\s*)(!default).*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(\\s*)(!global).*$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(\\s*)(!global).*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^([a-zA-Z]:.*)$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^([a-zA-Z]:.*)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(.+?[\\\\/]v4)[\\\\/]npm-watchpack-[^\\\\/]+-[\\da-f]{40}[\\\\/]node_modules[\\\\/]",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(.+?[\\\\/]v4)[\\\\/]npm-watchpack-[^\\\\/]+-[\\da-f]{40}[\\\\/]node_modules[\\\\/]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(.+?[\\\\/]node_modules[\\\\/])",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(.+?[\\\\/]node_modules[\\\\/])", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(.+?[\\\\/]cache[\\\\/][^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/])",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(.+?[\\\\/]cache[\\\\/][^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/])",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^([^@\\s]+@[^:\\s]+):(.+)$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^([^@\\s]+@[^:\\s]+):(.+)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.*?\\/manual\\/)(.*?)$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.*?\\/manual\\/)(.*?)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(\\s*\\*?\\s*)(.*)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(\\s*\\*?\\s*)(.*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\s*\\*?\\s*)", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\s*\\*?\\s*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(\\s*- )([\\w-]+)", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(\\s*- )([\\w-]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(.*rv:)(.*)(\\).*?)$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(.*rv:)(.*)(\\).*?)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(\\s*\\*)", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(\\s*\\*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(.*\\/\\.store\\/.+?)\\/node_modules\\/",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(.*\\/\\.store\\/.+?)\\/node_modules\\/",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(\\s*import\\s+)\\{\\s*([A-Za-z_$][\\w$]*)\\s*\\}(\\s+from\\s+['\"]([^'\"]+\\.astro)['\"])",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(\\s*import\\s+)\\{\\s*([A-Za-z_$][\\w$]*)\\s*\\}(\\s+from\\s+['\"]([^'\"]+\\.astro)['\"])",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([+-]?[\\d.]+)e[+-]?0+$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([+-]?[\\d.]+)e[+-]?0+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^([│ ].{2}[├│ ].{2}[^\\n]+\\n)(([│ ]).{2}[├└].{2}[^\\n]*\\n[│ ].{2}[│ ].{2}[├└]─)",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^([│ ].{2}[├│ ].{2}[^\\n]+\\n)(([│ ]).{2}[├└].{2}[^\\n]*\\n[│ ].{2}[│ ].{2}[├└]─)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?<openingTagSuffix>\\[if(?<condition>[^\\]]*)\\]>)(?<data>.*?)<!\\s*\\[endif\\]$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?<openingTagSuffix>\\[if(?<condition>[^\\]]*)\\]>)(?<data>.*?)<!\\s*\\[endif\\]$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(version\\s*=\\s*)\"[^\"]*\"",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(version\\s*=\\s*)\"[^\"]*\"", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(::?)([-\\w]+)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(::?)([-\\w]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(<\\/?[a-z][^<>]*>)", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(<\\/?[a-z][^<>]*>)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(https?:\\/\\/[^/:]+):\\*$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(https?:\\/\\/[^/:]+):\\*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(https?:\\/{0,2})[^/?#]*@", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(https?:\\/{0,2})[^/?#]*@", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2919usize,
        id: "8bc614f906429f36",
        pattern: "(^\\s+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/dependencies.ts",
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
        index: 2918usize,
        id: "556f9e68ee5f3d66",
        pattern: "(^\\s*at .*?\\(?)([^()]+)(:\\d+:\\d+\\)?.*$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 2923usize,
        id: "e2acbeccc22e67c8",
        pattern: "(^https?:\\/\\/[^\\/]+).*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/LoaderUtils.js",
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
        index: 692usize,
        id: "69d0eb8b45acfb7d",
        pattern: "(.*Edg\\/)(.*?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 2469usize,
        id: "b588cee47185c02f",
        pattern: "([^(]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/create-manifest.ts",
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
        index: 712usize,
        id: "1512355a35261454",
        pattern: "(.+)\\[([^\\]]+)\\]\\.?(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/queryable.js",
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
        index: 709usize,
        id: "ea7735c7d8dda712",
        pattern: "(.+)\\.trace$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/traceLoader.ts",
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
        index: 2482usize,
        id: "022b396da88382de",
        pattern: "([^/\\\\]+)\\.\\w+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/transform.ts",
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
        index: 667usize,
        id: "38f034c072901c10",
        pattern: "(.*?)([^\\d.-]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-config/src/stringToBytes.ts",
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
        index: 2825usize,
        id: "0e0486d365e7dc7c",
        pattern: "(\\s*)(!default).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
        index: 2826usize,
        id: "d7f6c1fe65b5dc96",
        pattern: "(\\s*)(!global).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
        index: 9853usize,
        id: "303952fb2fab792e",
        pattern: "^([a-zA-Z]:.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 8954usize,
        id: "55c61a578cdd0fa2",
        pattern: "^(.+?[\\\\/]v4)[\\\\/]npm-watchpack-[^\\\\/]+-[\\da-f]{40}[\\\\/]node_modules[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 8953usize,
        id: "be518eb64fcc77e8",
        pattern: "^(.+?[\\\\/]node_modules[\\\\/])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 8952usize,
        id: "caffa82fd8b8ed31",
        pattern: "^(.+?[\\\\/]cache[\\\\/][^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 9801usize,
        id: "4815359607f37ab2",
        pattern: "^([^@\\s]+@[^:\\s]+):(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/git-resolver/src/createGitHostedPkgId.ts",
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
        index: 8897usize,
        id: "647405779d5f80dd",
        pattern: "^(.*?\\/manual\\/)(.*?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/lesson.js",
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
        index: 10059usize,
        id: "a586bf5713b90b90",
        pattern: "^(\\s*\\*?\\s*)(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 10058usize,
        id: "099be13e4ba20747",
        pattern: "^(\\s*\\*?\\s*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 10053usize,
        id: "9bfe7d1df615a2f6",
        pattern: "^(\\s*- )([\\w-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/ariaModeView.tsx",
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
        index: 8905usize,
        id: "be23f58d6c6977bc",
        pattern: "^(.*rv:)(.*)(\\).*?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 10057usize,
        id: "8c86c7f2469f9171",
        pattern: "^(\\s*\\*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 8902usize,
        id: "1fb409103c8bbc49",
        pattern: "^(.*\\/\\.store\\/.+?)\\/node_modules\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/arborist/reify.js",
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
        index: 10062usize,
        id: "a939fd41a815dfd4",
        pattern: "^(\\s*import\\s+)\\{\\s*([A-Za-z_$][\\w$]*)\\s*\\}(\\s+from\\s+['\"]([^'\"]+\\.astro)['\"])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/typescript/utils.ts",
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
        index: 9627usize,
        id: "d1a6234a199e47e3",
        pattern: "^([+-]?[\\d.]+)e[+-]?0+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/print-number.js",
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
        index: 9876usize,
        id: "71cc121d103b93e5",
        pattern: "^([│ ].{2}[├│ ].{2}[^\\n]+\\n)(([│ ]).{2}[├└].{2}[^\\n]*\\n[│ ].{2}[│ ].{2}[├└]─)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/treeUtils.ts",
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
        index: 9365usize,
        id: "739d88e5aa544ce6",
        pattern: "^(?<openingTagSuffix>\\[if(?<condition>[^\\]]*)\\]>)(?<data>.*?)<!\\s*\\[endif\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/parse/conditional-comment.js",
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
        index: 10280usize,
        id: "020b78c89c682dd1",
        pattern: "^(version\\s*=\\s*)\"[^\"]*\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.meta-updater/src/index.ts",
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
        index: 8978usize,
        id: "d48df7db1909a63b",
        pattern: "^(::?)([-\\w]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 8983usize,
        id: "c00eedb487a43b74",
        pattern: "^(<\\/?[a-z][^<>]*>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10179usize,
        id: "40695ab6098a3a94",
        pattern: "^(https?:\\/\\/[^/:]+):\\*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/context.ts",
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
        index: 10180usize,
        id: "901f667cce420f2a",
        pattern: "^(https?:\\/{0,2})[^/?#]*@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/buildFullPath.js",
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
    fn setup_native_8bc614f906429f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BC614F906429F36,
        GROUP_NAME,
        "count_javascript_s_8bc614f906429f36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bc614f906429f36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bc614f906429f36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bc614f906429f36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bc614f906429f36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bc614f906429f36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bc614f906429f36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bc614f906429f36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bc614f906429f36)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bc614f906429f36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bc614f906429f36)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bc614f906429f36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bc614f906429f36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bc614f906429f36)]
    fn native_8bc614f906429f36(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bc614f906429f36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bc614f906429f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8BC614F906429F36, GROUP_NAME, "count_rust_s_8bc614f906429f36")]
    #[bench::empty(args = (0usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bc614f906429f36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bc614f906429f36)]
    fn rust_8bc614f906429f36(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bc614f906429f36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bc614f906429f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BC614F906429F36,
        GROUP_NAME,
        "count_rust_s_8bc614f906429f36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bc614f906429f36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bc614f906429f36)]
    fn reference_8bc614f906429f36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bc614f906429f36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_556f9e68ee5f3d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_556F9E68EE5F3D66,
        GROUP_NAME,
        "count_javascript_s_at_d_d_556f9e68ee5f3d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::space_run(args = (8usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::alternating(args = (10usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_556f9e68ee5f3d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_556f9e68ee5f3d66)]
    fn native_556f9e68ee5f3d66(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_556f9e68ee5f3d66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_556f9e68ee5f3d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_556F9E68EE5F3D66,
        GROUP_NAME,
        "count_rust_s_at_d_d_556f9e68ee5f3d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_556f9e68ee5f3d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_556f9e68ee5f3d66)]
    fn rust_556f9e68ee5f3d66(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_556f9e68ee5f3d66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_556f9e68ee5f3d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_556F9E68EE5F3D66,
        GROUP_NAME,
        "count_rust_s_at_d_d_556f9e68ee5f3d66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_556f9e68ee5f3d66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_556f9e68ee5f3d66)]
    fn reference_556f9e68ee5f3d66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_556f9e68ee5f3d66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2acbeccc22e67c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2ACBECCC22E67C8,
        GROUP_NAME,
        "count_javascript_https_e2acbeccc22e67c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2acbeccc22e67c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2acbeccc22e67c8)]
    fn native_e2acbeccc22e67c8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2acbeccc22e67c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2acbeccc22e67c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2ACBECCC22E67C8, GROUP_NAME, "count_rust_https_e2acbeccc22e67c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2acbeccc22e67c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2acbeccc22e67c8)]
    fn rust_e2acbeccc22e67c8(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2acbeccc22e67c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2acbeccc22e67c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2ACBECCC22E67C8,
        GROUP_NAME,
        "count_rust_https_e2acbeccc22e67c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2acbeccc22e67c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2acbeccc22e67c8)]
    fn reference_e2acbeccc22e67c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2acbeccc22e67c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69d0eb8b45acfb7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69D0EB8B45ACFB7D,
        GROUP_NAME,
        "count_javascript_edg_69d0eb8b45acfb7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69d0eb8b45acfb7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69d0eb8b45acfb7d)]
    fn native_69d0eb8b45acfb7d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69d0eb8b45acfb7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69d0eb8b45acfb7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_69D0EB8B45ACFB7D, GROUP_NAME, "count_rust_edg_69d0eb8b45acfb7d")]
    #[bench::empty(args = (0usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69d0eb8b45acfb7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69d0eb8b45acfb7d)]
    fn rust_69d0eb8b45acfb7d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69d0eb8b45acfb7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69d0eb8b45acfb7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69D0EB8B45ACFB7D,
        GROUP_NAME,
        "count_rust_edg_69d0eb8b45acfb7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69d0eb8b45acfb7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69d0eb8b45acfb7d)]
    fn reference_69d0eb8b45acfb7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69d0eb8b45acfb7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b588cee47185c02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B588CEE47185C02F,
        GROUP_NAME,
        "count_rust_pattern_b588cee47185c02f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b588cee47185c02f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b588cee47185c02f)]
    fn rust_b588cee47185c02f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b588cee47185c02f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b588cee47185c02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B588CEE47185C02F,
        GROUP_NAME,
        "count_rust_pattern_b588cee47185c02f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b588cee47185c02f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b588cee47185c02f)]
    fn reference_b588cee47185c02f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b588cee47185c02f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1512355a35261454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1512355A35261454,
        GROUP_NAME,
        "count_javascript_pattern_1512355a35261454"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1512355a35261454)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1512355a35261454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1512355a35261454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1512355a35261454)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1512355a35261454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1512355a35261454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1512355a35261454)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1512355a35261454)]
    #[bench::space_run(args = (8usize), setup = setup_native_1512355a35261454)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1512355a35261454)]
    #[bench::alternating(args = (10usize), setup = setup_native_1512355a35261454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1512355a35261454)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1512355a35261454)]
    fn native_1512355a35261454(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1512355a35261454"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1512355a35261454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1512355A35261454,
        GROUP_NAME,
        "count_rust_pattern_1512355a35261454"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1512355a35261454)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1512355a35261454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1512355a35261454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1512355a35261454)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1512355a35261454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1512355a35261454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1512355a35261454)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1512355a35261454)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1512355a35261454)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1512355a35261454)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1512355a35261454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1512355a35261454)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1512355a35261454)]
    fn rust_1512355a35261454(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1512355a35261454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1512355a35261454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1512355A35261454,
        GROUP_NAME,
        "count_rust_pattern_1512355a35261454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1512355a35261454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1512355a35261454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1512355a35261454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1512355a35261454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1512355a35261454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1512355a35261454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1512355a35261454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1512355a35261454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1512355a35261454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1512355a35261454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1512355a35261454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1512355a35261454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1512355a35261454)]
    fn reference_1512355a35261454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1512355a35261454"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea7735c7d8dda712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA7735C7D8DDA712,
        GROUP_NAME,
        "count_javascript_trace_ea7735c7d8dda712"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea7735c7d8dda712)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea7735c7d8dda712)]
    fn native_ea7735c7d8dda712(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea7735c7d8dda712"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea7735c7d8dda712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA7735C7D8DDA712, GROUP_NAME, "count_rust_trace_ea7735c7d8dda712")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea7735c7d8dda712)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea7735c7d8dda712)]
    fn rust_ea7735c7d8dda712(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea7735c7d8dda712"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea7735c7d8dda712(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA7735C7D8DDA712,
        GROUP_NAME,
        "count_rust_trace_ea7735c7d8dda712"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea7735c7d8dda712)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea7735c7d8dda712)]
    fn reference_ea7735c7d8dda712(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea7735c7d8dda712"
        );
        std::hint::black_box(result)
    }
    fn setup_native_022b396da88382de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_022B396DA88382DE,
        GROUP_NAME,
        "count_javascript_w_022b396da88382de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_022b396da88382de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_022b396da88382de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_022b396da88382de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_022b396da88382de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_022b396da88382de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_022b396da88382de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_022b396da88382de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_022b396da88382de)]
    #[bench::space_run(args = (8usize), setup = setup_native_022b396da88382de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_022b396da88382de)]
    #[bench::alternating(args = (10usize), setup = setup_native_022b396da88382de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_022b396da88382de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_022b396da88382de)]
    fn native_022b396da88382de(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_022b396da88382de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_022b396da88382de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_022B396DA88382DE, GROUP_NAME, "count_rust_w_022b396da88382de")]
    #[bench::empty(args = (0usize), setup = setup_rust_022b396da88382de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_022b396da88382de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_022b396da88382de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_022b396da88382de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_022b396da88382de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_022b396da88382de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_022b396da88382de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_022b396da88382de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_022b396da88382de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_022b396da88382de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_022b396da88382de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_022b396da88382de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_022b396da88382de)]
    fn rust_022b396da88382de(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_022b396da88382de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_022b396da88382de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_022B396DA88382DE,
        GROUP_NAME,
        "count_rust_w_022b396da88382de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_022b396da88382de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_022b396da88382de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_022b396da88382de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_022b396da88382de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_022b396da88382de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_022b396da88382de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_022b396da88382de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_022b396da88382de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_022b396da88382de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_022b396da88382de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_022b396da88382de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_022b396da88382de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_022b396da88382de)]
    fn reference_022b396da88382de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_022b396da88382de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38f034c072901c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38F034C072901C10,
        GROUP_NAME,
        "count_javascript_d_38f034c072901c10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38f034c072901c10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38f034c072901c10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38f034c072901c10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38f034c072901c10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38f034c072901c10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38f034c072901c10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38f034c072901c10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38f034c072901c10)]
    #[bench::space_run(args = (8usize), setup = setup_native_38f034c072901c10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38f034c072901c10)]
    #[bench::alternating(args = (10usize), setup = setup_native_38f034c072901c10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38f034c072901c10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38f034c072901c10)]
    fn native_38f034c072901c10(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38f034c072901c10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38f034c072901c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_38F034C072901C10, GROUP_NAME, "count_rust_d_38f034c072901c10")]
    #[bench::empty(args = (0usize), setup = setup_rust_38f034c072901c10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38f034c072901c10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38f034c072901c10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38f034c072901c10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38f034c072901c10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38f034c072901c10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38f034c072901c10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38f034c072901c10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38f034c072901c10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38f034c072901c10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38f034c072901c10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38f034c072901c10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38f034c072901c10)]
    fn rust_38f034c072901c10(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38f034c072901c10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38f034c072901c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38F034C072901C10,
        GROUP_NAME,
        "count_rust_d_38f034c072901c10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38f034c072901c10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38f034c072901c10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38f034c072901c10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38f034c072901c10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38f034c072901c10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38f034c072901c10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38f034c072901c10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38f034c072901c10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38f034c072901c10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38f034c072901c10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38f034c072901c10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38f034c072901c10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38f034c072901c10)]
    fn reference_38f034c072901c10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38f034c072901c10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e0486d365e7dc7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E0486D365E7DC7C,
        GROUP_NAME,
        "count_javascript_s_default_0e0486d365e7dc7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e0486d365e7dc7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e0486d365e7dc7c)]
    fn native_0e0486d365e7dc7c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e0486d365e7dc7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e0486d365e7dc7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E0486D365E7DC7C,
        GROUP_NAME,
        "count_rust_s_default_0e0486d365e7dc7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e0486d365e7dc7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e0486d365e7dc7c)]
    fn rust_0e0486d365e7dc7c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e0486d365e7dc7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e0486d365e7dc7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E0486D365E7DC7C,
        GROUP_NAME,
        "count_rust_s_default_0e0486d365e7dc7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e0486d365e7dc7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e0486d365e7dc7c)]
    fn reference_0e0486d365e7dc7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e0486d365e7dc7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7f6c1fe65b5dc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7F6C1FE65B5DC96,
        GROUP_NAME,
        "count_javascript_s_global_d7f6c1fe65b5dc96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7f6c1fe65b5dc96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7f6c1fe65b5dc96)]
    fn native_d7f6c1fe65b5dc96(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7f6c1fe65b5dc96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7f6c1fe65b5dc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7F6C1FE65B5DC96,
        GROUP_NAME,
        "count_rust_s_global_d7f6c1fe65b5dc96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7f6c1fe65b5dc96)]
    fn rust_d7f6c1fe65b5dc96(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7f6c1fe65b5dc96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7f6c1fe65b5dc96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7F6C1FE65B5DC96,
        GROUP_NAME,
        "count_rust_s_global_d7f6c1fe65b5dc96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7f6c1fe65b5dc96)]
    fn reference_d7f6c1fe65b5dc96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7f6c1fe65b5dc96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_303952fb2fab792e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_303952FB2FAB792E,
        GROUP_NAME,
        "count_javascript_a_za_z_303952fb2fab792e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_303952fb2fab792e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_303952fb2fab792e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_303952fb2fab792e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_303952fb2fab792e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_303952fb2fab792e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_303952fb2fab792e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_303952fb2fab792e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_303952fb2fab792e)]
    #[bench::space_run(args = (8usize), setup = setup_native_303952fb2fab792e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_303952fb2fab792e)]
    #[bench::alternating(args = (10usize), setup = setup_native_303952fb2fab792e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_303952fb2fab792e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_303952fb2fab792e)]
    fn native_303952fb2fab792e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_303952fb2fab792e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_303952fb2fab792e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_303952FB2FAB792E,
        GROUP_NAME,
        "count_rust_a_za_z_303952fb2fab792e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_303952fb2fab792e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_303952fb2fab792e)]
    fn rust_303952fb2fab792e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_303952fb2fab792e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_303952fb2fab792e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_303952FB2FAB792E,
        GROUP_NAME,
        "count_rust_a_za_z_303952fb2fab792e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_303952fb2fab792e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_303952fb2fab792e)]
    fn reference_303952fb2fab792e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_303952fb2fab792e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55c61a578cdd0fa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55C61A578CDD0FA2,
        GROUP_NAME,
        "count_javascript_v4_npm_watchpack_da_55c61a578cdd0fa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::space_run(args = (8usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::alternating(args = (10usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55c61a578cdd0fa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55c61a578cdd0fa2)]
    fn native_55c61a578cdd0fa2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55c61a578cdd0fa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55c61a578cdd0fa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55C61A578CDD0FA2,
        GROUP_NAME,
        "count_rust_v4_npm_watchpack_da_55c61a578cdd0fa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55c61a578cdd0fa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55c61a578cdd0fa2)]
    fn rust_55c61a578cdd0fa2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55c61a578cdd0fa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55c61a578cdd0fa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55C61A578CDD0FA2,
        GROUP_NAME,
        "count_rust_v4_npm_watchpack_da_55c61a578cdd0fa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55c61a578cdd0fa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55c61a578cdd0fa2)]
    fn reference_55c61a578cdd0fa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55c61a578cdd0fa2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be518eb64fcc77e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE518EB64FCC77E8,
        GROUP_NAME,
        "count_javascript_node_modules_be518eb64fcc77e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be518eb64fcc77e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be518eb64fcc77e8)]
    fn native_be518eb64fcc77e8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be518eb64fcc77e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be518eb64fcc77e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE518EB64FCC77E8,
        GROUP_NAME,
        "count_rust_node_modules_be518eb64fcc77e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be518eb64fcc77e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be518eb64fcc77e8)]
    fn rust_be518eb64fcc77e8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be518eb64fcc77e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be518eb64fcc77e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE518EB64FCC77E8,
        GROUP_NAME,
        "count_rust_node_modules_be518eb64fcc77e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be518eb64fcc77e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be518eb64fcc77e8)]
    fn reference_be518eb64fcc77e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be518eb64fcc77e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_caffa82fd8b8ed31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAFFA82FD8B8ED31,
        GROUP_NAME,
        "count_javascript_cache_zip_node_modules_caffa82fd8b8ed31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::space_run(args = (8usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::alternating(args = (10usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_caffa82fd8b8ed31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_caffa82fd8b8ed31)]
    fn native_caffa82fd8b8ed31(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_caffa82fd8b8ed31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_caffa82fd8b8ed31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAFFA82FD8B8ED31,
        GROUP_NAME,
        "count_rust_cache_zip_node_modules_caffa82fd8b8ed31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_caffa82fd8b8ed31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_caffa82fd8b8ed31)]
    fn rust_caffa82fd8b8ed31(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_caffa82fd8b8ed31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_caffa82fd8b8ed31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAFFA82FD8B8ED31,
        GROUP_NAME,
        "count_rust_cache_zip_node_modules_caffa82fd8b8ed31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_caffa82fd8b8ed31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_caffa82fd8b8ed31)]
    fn reference_caffa82fd8b8ed31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_caffa82fd8b8ed31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4815359607f37ab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4815359607F37AB2,
        GROUP_NAME,
        "count_javascript_s_s_4815359607f37ab2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4815359607f37ab2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4815359607f37ab2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4815359607f37ab2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4815359607f37ab2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4815359607f37ab2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4815359607f37ab2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4815359607f37ab2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4815359607f37ab2)]
    #[bench::space_run(args = (8usize), setup = setup_native_4815359607f37ab2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4815359607f37ab2)]
    #[bench::alternating(args = (10usize), setup = setup_native_4815359607f37ab2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4815359607f37ab2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4815359607f37ab2)]
    fn native_4815359607f37ab2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4815359607f37ab2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4815359607f37ab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4815359607F37AB2, GROUP_NAME, "count_rust_s_s_4815359607f37ab2")]
    #[bench::empty(args = (0usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4815359607f37ab2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4815359607f37ab2)]
    fn rust_4815359607f37ab2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4815359607f37ab2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4815359607f37ab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4815359607F37AB2,
        GROUP_NAME,
        "count_rust_s_s_4815359607f37ab2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4815359607f37ab2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4815359607f37ab2)]
    fn reference_4815359607f37ab2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4815359607f37ab2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_647405779d5f80dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_647405779D5F80DD,
        GROUP_NAME,
        "count_javascript_manual_647405779d5f80dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_647405779d5f80dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_647405779d5f80dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_647405779d5f80dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_647405779d5f80dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_647405779d5f80dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_647405779d5f80dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_647405779d5f80dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_647405779d5f80dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_647405779d5f80dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_647405779d5f80dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_647405779d5f80dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_647405779d5f80dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_647405779d5f80dd)]
    fn native_647405779d5f80dd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_647405779d5f80dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_647405779d5f80dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_647405779D5F80DD,
        GROUP_NAME,
        "count_rust_manual_647405779d5f80dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_647405779d5f80dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_647405779d5f80dd)]
    fn rust_647405779d5f80dd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_647405779d5f80dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_647405779d5f80dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_647405779D5F80DD,
        GROUP_NAME,
        "count_rust_manual_647405779d5f80dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_647405779d5f80dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_647405779d5f80dd)]
    fn reference_647405779d5f80dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_647405779d5f80dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a586bf5713b90b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A586BF5713B90B90,
        GROUP_NAME,
        "count_javascript_s_s_a586bf5713b90b90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::space_run(args = (8usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::alternating(args = (10usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a586bf5713b90b90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a586bf5713b90b90)]
    fn native_a586bf5713b90b90(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a586bf5713b90b90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a586bf5713b90b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A586BF5713B90B90, GROUP_NAME, "count_rust_s_s_a586bf5713b90b90")]
    #[bench::empty(args = (0usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a586bf5713b90b90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a586bf5713b90b90)]
    fn rust_a586bf5713b90b90(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a586bf5713b90b90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a586bf5713b90b90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A586BF5713B90B90,
        GROUP_NAME,
        "count_rust_s_s_a586bf5713b90b90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a586bf5713b90b90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a586bf5713b90b90)]
    fn reference_a586bf5713b90b90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a586bf5713b90b90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_099be13e4ba20747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_099BE13E4BA20747,
        GROUP_NAME,
        "count_javascript_s_s_099be13e4ba20747"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_099be13e4ba20747)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_099be13e4ba20747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_099be13e4ba20747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_099be13e4ba20747)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_099be13e4ba20747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_099be13e4ba20747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_099be13e4ba20747)]
    #[bench::zero_run(args = (7usize), setup = setup_native_099be13e4ba20747)]
    #[bench::space_run(args = (8usize), setup = setup_native_099be13e4ba20747)]
    #[bench::newline_run(args = (9usize), setup = setup_native_099be13e4ba20747)]
    #[bench::alternating(args = (10usize), setup = setup_native_099be13e4ba20747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_099be13e4ba20747)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_099be13e4ba20747)]
    fn native_099be13e4ba20747(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_099be13e4ba20747"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_099be13e4ba20747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_099BE13E4BA20747, GROUP_NAME, "count_rust_s_s_099be13e4ba20747")]
    #[bench::empty(args = (0usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::space_run(args = (8usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::alternating(args = (10usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_099be13e4ba20747)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_099be13e4ba20747)]
    fn rust_099be13e4ba20747(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_099be13e4ba20747"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_099be13e4ba20747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_099BE13E4BA20747,
        GROUP_NAME,
        "count_rust_s_s_099be13e4ba20747"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_099be13e4ba20747)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_099be13e4ba20747)]
    fn reference_099be13e4ba20747(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_099be13e4ba20747"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bfe7d1df615a2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BFE7D1DF615A2F6,
        GROUP_NAME,
        "count_javascript_s_w_9bfe7d1df615a2f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bfe7d1df615a2f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bfe7d1df615a2f6)]
    fn native_9bfe7d1df615a2f6(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bfe7d1df615a2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bfe7d1df615a2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9BFE7D1DF615A2F6, GROUP_NAME, "count_rust_s_w_9bfe7d1df615a2f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bfe7d1df615a2f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bfe7d1df615a2f6)]
    fn rust_9bfe7d1df615a2f6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bfe7d1df615a2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bfe7d1df615a2f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BFE7D1DF615A2F6,
        GROUP_NAME,
        "count_rust_s_w_9bfe7d1df615a2f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bfe7d1df615a2f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bfe7d1df615a2f6)]
    fn reference_9bfe7d1df615a2f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bfe7d1df615a2f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be23f58d6c6977bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE23F58D6C6977BC,
        GROUP_NAME,
        "count_javascript_rv_be23f58d6c6977bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be23f58d6c6977bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be23f58d6c6977bc)]
    fn native_be23f58d6c6977bc(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be23f58d6c6977bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be23f58d6c6977bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE23F58D6C6977BC, GROUP_NAME, "count_rust_rv_be23f58d6c6977bc")]
    #[bench::empty(args = (0usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be23f58d6c6977bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be23f58d6c6977bc)]
    fn rust_be23f58d6c6977bc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be23f58d6c6977bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be23f58d6c6977bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE23F58D6C6977BC,
        GROUP_NAME,
        "count_rust_rv_be23f58d6c6977bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be23f58d6c6977bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be23f58d6c6977bc)]
    fn reference_be23f58d6c6977bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be23f58d6c6977bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c86c7f2469f9171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C86C7F2469F9171,
        GROUP_NAME,
        "count_javascript_s_8c86c7f2469f9171"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c86c7f2469f9171)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c86c7f2469f9171)]
    fn native_8c86c7f2469f9171(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c86c7f2469f9171"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c86c7f2469f9171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C86C7F2469F9171, GROUP_NAME, "count_rust_s_8c86c7f2469f9171")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c86c7f2469f9171)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c86c7f2469f9171)]
    fn rust_8c86c7f2469f9171(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c86c7f2469f9171"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c86c7f2469f9171(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C86C7F2469F9171,
        GROUP_NAME,
        "count_rust_s_8c86c7f2469f9171"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c86c7f2469f9171)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c86c7f2469f9171)]
    fn reference_8c86c7f2469f9171(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c86c7f2469f9171"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1fb409103c8bbc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1FB409103C8BBC49,
        GROUP_NAME,
        "count_javascript_store_node_modules_1fb409103c8bbc49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::space_run(args = (8usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::alternating(args = (10usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1fb409103c8bbc49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1fb409103c8bbc49)]
    fn native_1fb409103c8bbc49(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1fb409103c8bbc49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fb409103c8bbc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FB409103C8BBC49,
        GROUP_NAME,
        "count_rust_store_node_modules_1fb409103c8bbc49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fb409103c8bbc49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fb409103c8bbc49)]
    fn rust_1fb409103c8bbc49(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fb409103c8bbc49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fb409103c8bbc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FB409103C8BBC49,
        GROUP_NAME,
        "count_rust_store_node_modules_1fb409103c8bbc49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fb409103c8bbc49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fb409103c8bbc49)]
    fn reference_1fb409103c8bbc49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fb409103c8bbc49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a939fd41a815dfd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A939FD41A815DFD4,
        GROUP_NAME,
        "count_javascript_s_import_s_s_a939fd41a815dfd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a939fd41a815dfd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a939fd41a815dfd4)]
    fn native_a939fd41a815dfd4(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a939fd41a815dfd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a939fd41a815dfd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A939FD41A815DFD4,
        GROUP_NAME,
        "count_rust_s_import_s_s_a939fd41a815dfd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a939fd41a815dfd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a939fd41a815dfd4)]
    fn rust_a939fd41a815dfd4(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a939fd41a815dfd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a939fd41a815dfd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A939FD41A815DFD4,
        GROUP_NAME,
        "count_rust_s_import_s_s_a939fd41a815dfd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a939fd41a815dfd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a939fd41a815dfd4)]
    fn reference_a939fd41a815dfd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a939fd41a815dfd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1a6234a199e47e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1A6234A199E47E3,
        GROUP_NAME,
        "count_javascript_d_e_0_d1a6234a199e47e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1a6234a199e47e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1a6234a199e47e3)]
    fn native_d1a6234a199e47e3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1a6234a199e47e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1a6234a199e47e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D1A6234A199E47E3, GROUP_NAME, "count_rust_d_e_0_d1a6234a199e47e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1a6234a199e47e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1a6234a199e47e3)]
    fn rust_d1a6234a199e47e3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1a6234a199e47e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1a6234a199e47e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1A6234A199E47E3,
        GROUP_NAME,
        "count_rust_d_e_0_d1a6234a199e47e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1a6234a199e47e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1a6234a199e47e3)]
    fn reference_d1a6234a199e47e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1a6234a199e47e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71cc121d103b93e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71CC121D103B93E5,
        GROUP_NAME,
        "count_javascript_2_2_n_n_71cc121d103b93e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71cc121d103b93e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71cc121d103b93e5)]
    fn native_71cc121d103b93e5(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71cc121d103b93e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71cc121d103b93e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71CC121D103B93E5,
        GROUP_NAME,
        "count_rust_2_2_n_n_71cc121d103b93e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71cc121d103b93e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71cc121d103b93e5)]
    fn rust_71cc121d103b93e5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71cc121d103b93e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71cc121d103b93e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71CC121D103B93E5,
        GROUP_NAME,
        "count_rust_2_2_n_n_71cc121d103b93e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71cc121d103b93e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71cc121d103b93e5)]
    fn reference_71cc121d103b93e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71cc121d103b93e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_739d88e5aa544ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_739D88E5AA544CE6,
        GROUP_NAME,
        "count_javascript_openingtagsuffix_if_conditio_739d88e5aa544ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::space_run(args = (8usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::alternating(args = (10usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_739d88e5aa544ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_739d88e5aa544ce6)]
    fn native_739d88e5aa544ce6(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_739d88e5aa544ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_739d88e5aa544ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_739D88E5AA544CE6,
        GROUP_NAME,
        "count_rust_openingtagsuffix_if_conditio_739d88e5aa544ce6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_739d88e5aa544ce6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_739d88e5aa544ce6)]
    fn rust_739d88e5aa544ce6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_739d88e5aa544ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_739d88e5aa544ce6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_739D88E5AA544CE6,
        GROUP_NAME,
        "count_rust_openingtagsuffix_if_conditio_739d88e5aa544ce6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_739d88e5aa544ce6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_739d88e5aa544ce6)]
    fn reference_739d88e5aa544ce6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_739d88e5aa544ce6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_020b78c89c682dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_020B78C89C682DD1,
        GROUP_NAME,
        "count_javascript_version_s_s_020b78c89c682dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_020b78c89c682dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_020b78c89c682dd1)]
    fn native_020b78c89c682dd1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_020b78c89c682dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_020b78c89c682dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_020B78C89C682DD1,
        GROUP_NAME,
        "count_rust_version_s_s_020b78c89c682dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_020b78c89c682dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_020b78c89c682dd1)]
    fn rust_020b78c89c682dd1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_020b78c89c682dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_020b78c89c682dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_020B78C89C682DD1,
        GROUP_NAME,
        "count_rust_version_s_s_020b78c89c682dd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_020b78c89c682dd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_020b78c89c682dd1)]
    fn reference_020b78c89c682dd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_020b78c89c682dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d48df7db1909a63b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D48DF7DB1909A63B,
        GROUP_NAME,
        "count_javascript_w_d48df7db1909a63b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d48df7db1909a63b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d48df7db1909a63b)]
    fn native_d48df7db1909a63b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d48df7db1909a63b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d48df7db1909a63b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D48DF7DB1909A63B, GROUP_NAME, "count_rust_w_d48df7db1909a63b")]
    #[bench::empty(args = (0usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d48df7db1909a63b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d48df7db1909a63b)]
    fn rust_d48df7db1909a63b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d48df7db1909a63b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d48df7db1909a63b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D48DF7DB1909A63B,
        GROUP_NAME,
        "count_rust_w_d48df7db1909a63b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d48df7db1909a63b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d48df7db1909a63b)]
    fn reference_d48df7db1909a63b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d48df7db1909a63b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c00eedb487a43b74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C00EEDB487A43B74, GROUP_NAME, "count_rust_a_z_c00eedb487a43b74")]
    #[bench::empty(args = (0usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c00eedb487a43b74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c00eedb487a43b74)]
    fn rust_c00eedb487a43b74(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c00eedb487a43b74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c00eedb487a43b74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C00EEDB487A43B74,
        GROUP_NAME,
        "count_rust_a_z_c00eedb487a43b74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c00eedb487a43b74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c00eedb487a43b74)]
    fn reference_c00eedb487a43b74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c00eedb487a43b74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40695ab6098a3a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_40695AB6098A3A94, GROUP_NAME, "count_rust_https_40695ab6098a3a94")]
    #[bench::empty(args = (0usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40695ab6098a3a94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40695ab6098a3a94)]
    fn rust_40695ab6098a3a94(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40695ab6098a3a94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40695ab6098a3a94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40695AB6098A3A94,
        GROUP_NAME,
        "count_rust_https_40695ab6098a3a94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40695ab6098a3a94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40695ab6098a3a94)]
    fn reference_40695ab6098a3a94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40695ab6098a3a94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_901f667cce420f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_901F667CCE420F2A,
        GROUP_NAME,
        "count_rust_https_0_2_901f667cce420f2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_901f667cce420f2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_901f667cce420f2a)]
    fn rust_901f667cce420f2a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_901f667cce420f2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_901f667cce420f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_901F667CCE420F2A,
        GROUP_NAME,
        "count_rust_https_0_2_901f667cce420f2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_901f667cce420f2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_901f667cce420f2a)]
    fn reference_901f667cce420f2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_901f667cce420f2a"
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
                criterion::BenchmarkId::new(NATIVE_8BC614F906429F36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bc614f906429f36(regime);
                    bencher.iter(|| native_8bc614f906429f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BC614F906429F36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bc614f906429f36(regime);
                    bencher.iter(|| rust_8bc614f906429f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BC614F906429F36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bc614f906429f36(regime);
                    bencher.iter(|| reference_8bc614f906429f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_556F9E68EE5F3D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_556f9e68ee5f3d66(regime);
                    bencher.iter(|| native_556f9e68ee5f3d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_556F9E68EE5F3D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_556f9e68ee5f3d66(regime);
                    bencher.iter(|| rust_556f9e68ee5f3d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_556F9E68EE5F3D66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_556f9e68ee5f3d66(regime);
                    bencher.iter(|| reference_556f9e68ee5f3d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2ACBECCC22E67C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2acbeccc22e67c8(regime);
                    bencher.iter(|| native_e2acbeccc22e67c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2ACBECCC22E67C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2acbeccc22e67c8(regime);
                    bencher.iter(|| rust_e2acbeccc22e67c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2ACBECCC22E67C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2acbeccc22e67c8(regime);
                    bencher.iter(|| reference_e2acbeccc22e67c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69D0EB8B45ACFB7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69d0eb8b45acfb7d(regime);
                    bencher.iter(|| native_69d0eb8b45acfb7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69D0EB8B45ACFB7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69d0eb8b45acfb7d(regime);
                    bencher.iter(|| rust_69d0eb8b45acfb7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69D0EB8B45ACFB7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69d0eb8b45acfb7d(regime);
                    bencher.iter(|| reference_69d0eb8b45acfb7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B588CEE47185C02F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b588cee47185c02f(regime);
                    bencher.iter(|| rust_b588cee47185c02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B588CEE47185C02F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b588cee47185c02f(regime);
                    bencher.iter(|| reference_b588cee47185c02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1512355A35261454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1512355a35261454(regime);
                    bencher.iter(|| native_1512355a35261454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1512355A35261454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1512355a35261454(regime);
                    bencher.iter(|| rust_1512355a35261454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1512355A35261454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1512355a35261454(regime);
                    bencher.iter(|| reference_1512355a35261454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA7735C7D8DDA712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea7735c7d8dda712(regime);
                    bencher.iter(|| native_ea7735c7d8dda712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA7735C7D8DDA712.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea7735c7d8dda712(regime);
                    bencher.iter(|| rust_ea7735c7d8dda712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA7735C7D8DDA712.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea7735c7d8dda712(regime);
                    bencher.iter(|| reference_ea7735c7d8dda712(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_022B396DA88382DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_022b396da88382de(regime);
                    bencher.iter(|| native_022b396da88382de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_022B396DA88382DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_022b396da88382de(regime);
                    bencher.iter(|| rust_022b396da88382de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_022B396DA88382DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_022b396da88382de(regime);
                    bencher.iter(|| reference_022b396da88382de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38F034C072901C10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38f034c072901c10(regime);
                    bencher.iter(|| native_38f034c072901c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38F034C072901C10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38f034c072901c10(regime);
                    bencher.iter(|| rust_38f034c072901c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38F034C072901C10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38f034c072901c10(regime);
                    bencher.iter(|| reference_38f034c072901c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E0486D365E7DC7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e0486d365e7dc7c(regime);
                    bencher.iter(|| native_0e0486d365e7dc7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E0486D365E7DC7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e0486d365e7dc7c(regime);
                    bencher.iter(|| rust_0e0486d365e7dc7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E0486D365E7DC7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e0486d365e7dc7c(regime);
                    bencher.iter(|| reference_0e0486d365e7dc7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7F6C1FE65B5DC96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7f6c1fe65b5dc96(regime);
                    bencher.iter(|| native_d7f6c1fe65b5dc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7F6C1FE65B5DC96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7f6c1fe65b5dc96(regime);
                    bencher.iter(|| rust_d7f6c1fe65b5dc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7F6C1FE65B5DC96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7f6c1fe65b5dc96(regime);
                    bencher.iter(|| reference_d7f6c1fe65b5dc96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_303952FB2FAB792E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_303952fb2fab792e(regime);
                    bencher.iter(|| native_303952fb2fab792e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_303952FB2FAB792E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_303952fb2fab792e(regime);
                    bencher.iter(|| rust_303952fb2fab792e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_303952FB2FAB792E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_303952fb2fab792e(regime);
                    bencher.iter(|| reference_303952fb2fab792e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55C61A578CDD0FA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55c61a578cdd0fa2(regime);
                    bencher.iter(|| native_55c61a578cdd0fa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55C61A578CDD0FA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55c61a578cdd0fa2(regime);
                    bencher.iter(|| rust_55c61a578cdd0fa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55C61A578CDD0FA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55c61a578cdd0fa2(regime);
                    bencher.iter(|| reference_55c61a578cdd0fa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE518EB64FCC77E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be518eb64fcc77e8(regime);
                    bencher.iter(|| native_be518eb64fcc77e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE518EB64FCC77E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be518eb64fcc77e8(regime);
                    bencher.iter(|| rust_be518eb64fcc77e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE518EB64FCC77E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be518eb64fcc77e8(regime);
                    bencher.iter(|| reference_be518eb64fcc77e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAFFA82FD8B8ED31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_caffa82fd8b8ed31(regime);
                    bencher.iter(|| native_caffa82fd8b8ed31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAFFA82FD8B8ED31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_caffa82fd8b8ed31(regime);
                    bencher.iter(|| rust_caffa82fd8b8ed31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAFFA82FD8B8ED31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_caffa82fd8b8ed31(regime);
                    bencher.iter(|| reference_caffa82fd8b8ed31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4815359607F37AB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4815359607f37ab2(regime);
                    bencher.iter(|| native_4815359607f37ab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4815359607F37AB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4815359607f37ab2(regime);
                    bencher.iter(|| rust_4815359607f37ab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4815359607F37AB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4815359607f37ab2(regime);
                    bencher.iter(|| reference_4815359607f37ab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_647405779D5F80DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_647405779d5f80dd(regime);
                    bencher.iter(|| native_647405779d5f80dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_647405779D5F80DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_647405779d5f80dd(regime);
                    bencher.iter(|| rust_647405779d5f80dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_647405779D5F80DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_647405779d5f80dd(regime);
                    bencher.iter(|| reference_647405779d5f80dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A586BF5713B90B90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a586bf5713b90b90(regime);
                    bencher.iter(|| native_a586bf5713b90b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A586BF5713B90B90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a586bf5713b90b90(regime);
                    bencher.iter(|| rust_a586bf5713b90b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A586BF5713B90B90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a586bf5713b90b90(regime);
                    bencher.iter(|| reference_a586bf5713b90b90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_099BE13E4BA20747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_099be13e4ba20747(regime);
                    bencher.iter(|| native_099be13e4ba20747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_099BE13E4BA20747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_099be13e4ba20747(regime);
                    bencher.iter(|| rust_099be13e4ba20747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_099BE13E4BA20747.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_099be13e4ba20747(regime);
                    bencher.iter(|| reference_099be13e4ba20747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BFE7D1DF615A2F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bfe7d1df615a2f6(regime);
                    bencher.iter(|| native_9bfe7d1df615a2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BFE7D1DF615A2F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bfe7d1df615a2f6(regime);
                    bencher.iter(|| rust_9bfe7d1df615a2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BFE7D1DF615A2F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bfe7d1df615a2f6(regime);
                    bencher.iter(|| reference_9bfe7d1df615a2f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE23F58D6C6977BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be23f58d6c6977bc(regime);
                    bencher.iter(|| native_be23f58d6c6977bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE23F58D6C6977BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be23f58d6c6977bc(regime);
                    bencher.iter(|| rust_be23f58d6c6977bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE23F58D6C6977BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be23f58d6c6977bc(regime);
                    bencher.iter(|| reference_be23f58d6c6977bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C86C7F2469F9171.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c86c7f2469f9171(regime);
                    bencher.iter(|| native_8c86c7f2469f9171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C86C7F2469F9171.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c86c7f2469f9171(regime);
                    bencher.iter(|| rust_8c86c7f2469f9171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C86C7F2469F9171.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c86c7f2469f9171(regime);
                    bencher.iter(|| reference_8c86c7f2469f9171(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1FB409103C8BBC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1fb409103c8bbc49(regime);
                    bencher.iter(|| native_1fb409103c8bbc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FB409103C8BBC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fb409103c8bbc49(regime);
                    bencher.iter(|| rust_1fb409103c8bbc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FB409103C8BBC49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fb409103c8bbc49(regime);
                    bencher.iter(|| reference_1fb409103c8bbc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A939FD41A815DFD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a939fd41a815dfd4(regime);
                    bencher.iter(|| native_a939fd41a815dfd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A939FD41A815DFD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a939fd41a815dfd4(regime);
                    bencher.iter(|| rust_a939fd41a815dfd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A939FD41A815DFD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a939fd41a815dfd4(regime);
                    bencher.iter(|| reference_a939fd41a815dfd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1A6234A199E47E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1a6234a199e47e3(regime);
                    bencher.iter(|| native_d1a6234a199e47e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1A6234A199E47E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1a6234a199e47e3(regime);
                    bencher.iter(|| rust_d1a6234a199e47e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1A6234A199E47E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1a6234a199e47e3(regime);
                    bencher.iter(|| reference_d1a6234a199e47e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71CC121D103B93E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71cc121d103b93e5(regime);
                    bencher.iter(|| native_71cc121d103b93e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71CC121D103B93E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71cc121d103b93e5(regime);
                    bencher.iter(|| rust_71cc121d103b93e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71CC121D103B93E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71cc121d103b93e5(regime);
                    bencher.iter(|| reference_71cc121d103b93e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_739D88E5AA544CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_739d88e5aa544ce6(regime);
                    bencher.iter(|| native_739d88e5aa544ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_739D88E5AA544CE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_739d88e5aa544ce6(regime);
                    bencher.iter(|| rust_739d88e5aa544ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_739D88E5AA544CE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_739d88e5aa544ce6(regime);
                    bencher.iter(|| reference_739d88e5aa544ce6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_020B78C89C682DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_020b78c89c682dd1(regime);
                    bencher.iter(|| native_020b78c89c682dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_020B78C89C682DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_020b78c89c682dd1(regime);
                    bencher.iter(|| rust_020b78c89c682dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_020B78C89C682DD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_020b78c89c682dd1(regime);
                    bencher.iter(|| reference_020b78c89c682dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D48DF7DB1909A63B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d48df7db1909a63b(regime);
                    bencher.iter(|| native_d48df7db1909a63b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D48DF7DB1909A63B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d48df7db1909a63b(regime);
                    bencher.iter(|| rust_d48df7db1909a63b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D48DF7DB1909A63B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d48df7db1909a63b(regime);
                    bencher.iter(|| reference_d48df7db1909a63b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C00EEDB487A43B74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c00eedb487a43b74(regime);
                    bencher.iter(|| rust_c00eedb487a43b74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C00EEDB487A43B74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c00eedb487a43b74(regime);
                    bencher.iter(|| reference_c00eedb487a43b74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40695AB6098A3A94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40695ab6098a3a94(regime);
                    bencher.iter(|| rust_40695ab6098a3a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40695AB6098A3A94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40695ab6098a3a94(regime);
                    bencher.iter(|| reference_40695ab6098a3a94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_901F667CCE420F2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_901f667cce420f2a(regime);
                    bencher.iter(|| rust_901f667cce420f2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_901F667CCE420F2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_901f667cce420f2a(regime);
                    bencher.iter(|| reference_901f667cce420f2a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8BC614F906429F36 , RUST_8BC614F906429F36 , REFERENCE_8BC614F906429F36 , NATIVE_556F9E68EE5F3D66 , RUST_556F9E68EE5F3D66 , REFERENCE_556F9E68EE5F3D66 , NATIVE_E2ACBECCC22E67C8 , RUST_E2ACBECCC22E67C8 , REFERENCE_E2ACBECCC22E67C8 , NATIVE_69D0EB8B45ACFB7D , RUST_69D0EB8B45ACFB7D , REFERENCE_69D0EB8B45ACFB7D , RUST_B588CEE47185C02F , REFERENCE_B588CEE47185C02F , NATIVE_1512355A35261454 , RUST_1512355A35261454 , REFERENCE_1512355A35261454 , NATIVE_EA7735C7D8DDA712 , RUST_EA7735C7D8DDA712 , REFERENCE_EA7735C7D8DDA712 , NATIVE_022B396DA88382DE , RUST_022B396DA88382DE , REFERENCE_022B396DA88382DE , NATIVE_38F034C072901C10 , RUST_38F034C072901C10 , REFERENCE_38F034C072901C10 , NATIVE_0E0486D365E7DC7C , RUST_0E0486D365E7DC7C , REFERENCE_0E0486D365E7DC7C , NATIVE_D7F6C1FE65B5DC96 , RUST_D7F6C1FE65B5DC96 , REFERENCE_D7F6C1FE65B5DC96 , NATIVE_303952FB2FAB792E , RUST_303952FB2FAB792E , REFERENCE_303952FB2FAB792E , NATIVE_55C61A578CDD0FA2 , RUST_55C61A578CDD0FA2 , REFERENCE_55C61A578CDD0FA2 , NATIVE_BE518EB64FCC77E8 , RUST_BE518EB64FCC77E8 , REFERENCE_BE518EB64FCC77E8 , NATIVE_CAFFA82FD8B8ED31 , RUST_CAFFA82FD8B8ED31 , REFERENCE_CAFFA82FD8B8ED31 , NATIVE_4815359607F37AB2 , RUST_4815359607F37AB2 , REFERENCE_4815359607F37AB2 , NATIVE_647405779D5F80DD , RUST_647405779D5F80DD , REFERENCE_647405779D5F80DD , NATIVE_A586BF5713B90B90 , RUST_A586BF5713B90B90 , REFERENCE_A586BF5713B90B90 , NATIVE_099BE13E4BA20747 , RUST_099BE13E4BA20747 , REFERENCE_099BE13E4BA20747 , NATIVE_9BFE7D1DF615A2F6 , RUST_9BFE7D1DF615A2F6 , REFERENCE_9BFE7D1DF615A2F6 , NATIVE_BE23F58D6C6977BC , RUST_BE23F58D6C6977BC , REFERENCE_BE23F58D6C6977BC , NATIVE_8C86C7F2469F9171 , RUST_8C86C7F2469F9171 , REFERENCE_8C86C7F2469F9171 , NATIVE_1FB409103C8BBC49 , RUST_1FB409103C8BBC49 , REFERENCE_1FB409103C8BBC49 , NATIVE_A939FD41A815DFD4 , RUST_A939FD41A815DFD4 , REFERENCE_A939FD41A815DFD4 , NATIVE_D1A6234A199E47E3 , RUST_D1A6234A199E47E3 , REFERENCE_D1A6234A199E47E3 , NATIVE_71CC121D103B93E5 , RUST_71CC121D103B93E5 , REFERENCE_71CC121D103B93E5 , NATIVE_739D88E5AA544CE6 , RUST_739D88E5AA544CE6 , REFERENCE_739D88E5AA544CE6 , NATIVE_020B78C89C682DD1 , RUST_020B78C89C682DD1 , REFERENCE_020B78C89C682DD1 , NATIVE_D48DF7DB1909A63B , RUST_D48DF7DB1909A63B , REFERENCE_D48DF7DB1909A63B , RUST_C00EEDB487A43B74 , REFERENCE_C00EEDB487A43B74 , RUST_40695AB6098A3A94 , REFERENCE_40695AB6098A3A94 , RUST_901F667CCE420F2A , REFERENCE_901F667CCE420F2A] , } , } ,);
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
