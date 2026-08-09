//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(.+?)[\\\\/]cache[\\\\/]watchpack-npm-[^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/]",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(.+?)[\\\\/]cache[\\\\/]watchpack-npm-[^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/]",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(.+?)[\\\\/]watchpack-npm-[^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/]",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(.+?)[\\\\/]watchpack-npm-[^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?<value>.+?)\\s+(?<flag>[a-z])$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(?<value>.+?)\\s+(?<flag>[a-z])$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(.+?)(\\(\\))?\\s+from\\s+(.+)$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(.+?)(\\(\\))?\\s+from\\s+(.+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(.+?): (.*)$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(.+?): (.*)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([0-9.]+)(.*)$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([0-9.]+)(.*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^([a-z-]+)\\(\\s*<[a-z-]*selector[a-z-]*>",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^([a-z-]+)\\(\\s*<[a-z-]*selector[a-z-]*>",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([A-Za-z0-9_/]+):\\s", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([A-Za-z0-9_/]+):\\s", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(\\w+)\\s+includes\\s+(\\w+);",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\w+)\\s+includes\\s+(\\w+);", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^([\\d.,]+)[^.,\\w]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^([\\d.,]+)[^.,\\w]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(.+)\\s\\(#(\\d+)\\)$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(.+)\\s\\(#(\\d+)\\)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^([^-]+)-([a-z0-9+/=]+)$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^([^-]+)-([a-z0-9+/=]+)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(\\d+)x(\\d+)$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(\\d+)x(\\d+)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(.+) (.+)$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(.+) (.+)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(\\d+):(\\d+):", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(\\d+):(\\d+):", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(\\w+)\\(([^\\)]*)\\)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\w+)\\(([^\\)]*)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^([-\\w]+)\\(([^()]*)\\)$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^([-\\w]+)\\(([^()]*)\\)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^([^!]+)!=!", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^([^!]+)!=!", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\w+): ", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\w+): ", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(-+)((?:no-)*)(.*)$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(-+)((?:no-)*)(.*)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^([a-f0-9]{40})\\t([^\\n]+)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^([a-f0-9]{40})\\t([^\\n]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^([-+\\w]{1,25}):(?:\\/\\/)?",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^([-+\\w]{1,25}):(?:\\/\\/)?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^([\\w-]*?)([\\d]+)$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^([\\w-]*?)([\\d]+)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(.*?) \\[as (.*?)\\]$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(.*?) \\[as (.*?)\\]$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(.*?):[ \\t]*([^\\r\\n]*)$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(.*?):[ \\t]*([^\\r\\n]*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(\\s*)(.*?)(\\s*)$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(\\s*)(.*?)(\\s*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(\\s*)", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(\\s*)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(.*)\\b(.+?)$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(.*)\\b(.+?)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(\\s*)[^\\s]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(\\s*)[^\\s]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(.*):f(\\d+)$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(.*):f(\\d+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(.*) from (.*)$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(.*) from (.*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(.*);\\s*charset=.*$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(.*);\\s*charset=.*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8937usize,
        id: "0022276480f84084",
        pattern: "^(.+?)[\\\\/]cache[\\\\/]watchpack-npm-[^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 8938usize,
        id: "def37868d0c64c0b",
        pattern: "^(.+?)[\\\\/]watchpack-npm-[^\\\\/]+\\.zip[\\\\/]node_modules[\\\\/]",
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
        index: 9459usize,
        id: "1ee37790fdfba710",
        pattern: "^(?<value>.+?)\\s+(?<flag>[a-z])$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/misc.js",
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
        index: 8931usize,
        id: "737c29f7800a92bb",
        pattern: "^(.+?)(\\(\\))?\\s+from\\s+(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/WorkerAndWorkletPlugin.js",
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
        index: 8935usize,
        id: "b0c4fcbd5bf80d5b",
        pattern: "^(.+?): (.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 9649usize,
        id: "d64959fbdb7d2460",
        pattern: "^([0-9.]+)(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-js-config.ts",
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
        index: 9823usize,
        id: "5c7a5e3f9f9840c2",
        pattern: "^([a-z-]+)\\(\\s*<[a-z-]*selector[a-z-]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 9706usize,
        id: "785c03c3d3a30906",
        pattern: "^([A-Za-z0-9_/]+):\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 10083usize,
        id: "769a957925f7dca3",
        pattern: "^(\\w+)\\s+includes\\s+(\\w+);",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 9722usize,
        id: "0693e01fbc6c618e",
        pattern: "^([\\d.,]+)[^.,\\w]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/selectorGenerator.ts",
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
        index: 8923usize,
        id: "bc88a9203a66b856",
        pattern: "^(.+)\\s\\(#(\\d+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/release-helpers.js",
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
        index: 9770usize,
        id: "0c2c9ab618ba58f4",
        pattern: "^([^-]+)-([a-z0-9+/=]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/crypto/integrity/src/index.ts",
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
        index: 9980usize,
        id: "1f85c391d2fb9045",
        pattern: "^(\\d+)x(\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/base.ts",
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
        index: 8906usize,
        id: "a46b24c6fb60c575",
        pattern: "^(.+) (.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModule.js",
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
        index: 9966usize,
        id: "c33ac53847f05e4d",
        pattern: "^(\\d+):(\\d+):",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/vite-plugin-mdx.ts",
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
        index: 10079usize,
        id: "6d50560a49bbf9e1",
        pattern: "^(\\w+)\\(([^\\)]*)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/math/Color.js",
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
        index: 9642usize,
        id: "cf150756d3a0196a",
        pattern: "^([-\\w]+)\\(([^()]*)\\)$",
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
        index: 9761usize,
        id: "055dd9efa4e4445d",
        pattern: "^([^!]+)!=!",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 10074usize,
        id: "b9dc9f4ff28ed180",
        pattern: "^(\\w+): ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/junit.ts",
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
        index: 8824usize,
        id: "126c925b5c4d41c0",
        pattern: "^(-+)((?:no-)*)(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/completion.js",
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
        index: 9822usize,
        id: "b164687356333036",
        pattern: "^([a-f0-9]{40})\\t([^\\n]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 9634usize,
        id: "8b753cc9e061f15c",
        pattern: "^([-+\\w]{1,25}):(?:\\/\\/)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/parseProtocol.js",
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
        index: 9733usize,
        id: "2ce7fdc040627ddf",
        pattern: "^([\\w-]*?)([\\d]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/animation/AnimationClip.js",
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
        index: 8873usize,
        id: "5ac092e71bbc3615",
        pattern: "^(.*?) \\[as (.*?)\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/stackTrace.ts",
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
        index: 8888usize,
        id: "2e55c49b02848b9a",
        pattern: "^(.*?):[ \\t]*([^\\r\\n]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 10032usize,
        id: "bd46851072b34299",
        pattern: "^(\\s*)(.*?)(\\s*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/docgen/src/custom_markdown_documenter.ts",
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
        index: 10027usize,
        id: "ff121f33984fa493",
        pattern: "^(\\s*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 8868usize,
        id: "6f1b085652fb8bb9",
        pattern: "^(.*)\\b(.+?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/selectorGenerator.ts",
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
        index: 10049usize,
        id: "bbb0d133eafe6292",
        pattern: "^(\\s*)[^\\s]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/threejs-primitives.js",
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
        index: 8857usize,
        id: "af4bf03d0f0050d2",
        pattern: "^(.*):f(\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl-fallback/utils/WebGLTimestampQueryPool.js",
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
        index: 8841usize,
        id: "649952e200634f4f",
        pattern: "^(.*) from (.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CreateRequireParserPlugin.js",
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
        index: 8858usize,
        id: "4ff39161b1d80689",
        pattern: "^(.*);\\s*charset=.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/traceLoader.ts",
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
    fn setup_native_0022276480f84084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0022276480F84084,
        GROUP_NAME,
        "count_javascript_cache_watchpack_npm_zip_0022276480f84084"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0022276480f84084)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0022276480f84084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0022276480f84084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0022276480f84084)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0022276480f84084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0022276480f84084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0022276480f84084)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0022276480f84084)]
    #[bench::space_run(args = (8usize), setup = setup_native_0022276480f84084)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0022276480f84084)]
    #[bench::alternating(args = (10usize), setup = setup_native_0022276480f84084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0022276480f84084)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0022276480f84084)]
    fn native_0022276480f84084(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0022276480f84084"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0022276480f84084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0022276480F84084,
        GROUP_NAME,
        "count_rust_cache_watchpack_npm_zip_0022276480f84084"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0022276480f84084)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0022276480f84084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0022276480f84084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0022276480f84084)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0022276480f84084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0022276480f84084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0022276480f84084)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0022276480f84084)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0022276480f84084)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0022276480f84084)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0022276480f84084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0022276480f84084)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0022276480f84084)]
    fn rust_0022276480f84084(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0022276480f84084"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0022276480f84084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0022276480F84084,
        GROUP_NAME,
        "count_rust_cache_watchpack_npm_zip_0022276480f84084"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0022276480f84084)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0022276480f84084)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0022276480f84084)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0022276480f84084)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0022276480f84084)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0022276480f84084)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0022276480f84084)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0022276480f84084)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0022276480f84084)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0022276480f84084)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0022276480f84084)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0022276480f84084)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0022276480f84084)]
    fn reference_0022276480f84084(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0022276480f84084"
        );
        std::hint::black_box(result)
    }
    fn setup_native_def37868d0c64c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEF37868D0C64C0B,
        GROUP_NAME,
        "count_javascript_watchpack_npm_zip_node_def37868d0c64c0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_def37868d0c64c0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_def37868d0c64c0b)]
    fn native_def37868d0c64c0b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_def37868d0c64c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_def37868d0c64c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEF37868D0C64C0B,
        GROUP_NAME,
        "count_rust_watchpack_npm_zip_node_def37868d0c64c0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_def37868d0c64c0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_def37868d0c64c0b)]
    fn rust_def37868d0c64c0b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_def37868d0c64c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_def37868d0c64c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEF37868D0C64C0B,
        GROUP_NAME,
        "count_rust_watchpack_npm_zip_node_def37868d0c64c0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_def37868d0c64c0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_def37868d0c64c0b)]
    fn reference_def37868d0c64c0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_def37868d0c64c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ee37790fdfba710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EE37790FDFBA710,
        GROUP_NAME,
        "count_javascript_value_s_flag_a_1ee37790fdfba710"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ee37790fdfba710)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ee37790fdfba710)]
    fn native_1ee37790fdfba710(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ee37790fdfba710"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ee37790fdfba710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EE37790FDFBA710,
        GROUP_NAME,
        "count_rust_value_s_flag_a_1ee37790fdfba710"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ee37790fdfba710)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ee37790fdfba710)]
    fn rust_1ee37790fdfba710(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ee37790fdfba710"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ee37790fdfba710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EE37790FDFBA710,
        GROUP_NAME,
        "count_rust_value_s_flag_a_1ee37790fdfba710"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ee37790fdfba710)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ee37790fdfba710)]
    fn reference_1ee37790fdfba710(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ee37790fdfba710"
        );
        std::hint::black_box(result)
    }
    fn setup_native_737c29f7800a92bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_737C29F7800A92BB,
        GROUP_NAME,
        "count_javascript_s_from_s_737c29f7800a92bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_737c29f7800a92bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_737c29f7800a92bb)]
    fn native_737c29f7800a92bb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_737c29f7800a92bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_737c29f7800a92bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_737C29F7800A92BB,
        GROUP_NAME,
        "count_rust_s_from_s_737c29f7800a92bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_737c29f7800a92bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_737c29f7800a92bb)]
    fn rust_737c29f7800a92bb(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_737c29f7800a92bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_737c29f7800a92bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_737C29F7800A92BB,
        GROUP_NAME,
        "count_rust_s_from_s_737c29f7800a92bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_737c29f7800a92bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_737c29f7800a92bb)]
    fn reference_737c29f7800a92bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_737c29f7800a92bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0c4fcbd5bf80d5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0C4FCBD5BF80D5B,
        GROUP_NAME,
        "count_javascript_pattern_b0c4fcbd5bf80d5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0c4fcbd5bf80d5b)]
    fn native_b0c4fcbd5bf80d5b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0c4fcbd5bf80d5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0c4fcbd5bf80d5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0C4FCBD5BF80D5B,
        GROUP_NAME,
        "count_rust_pattern_b0c4fcbd5bf80d5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0c4fcbd5bf80d5b)]
    fn rust_b0c4fcbd5bf80d5b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0c4fcbd5bf80d5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0c4fcbd5bf80d5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0C4FCBD5BF80D5B,
        GROUP_NAME,
        "count_rust_pattern_b0c4fcbd5bf80d5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0c4fcbd5bf80d5b)]
    fn reference_b0c4fcbd5bf80d5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0c4fcbd5bf80d5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d64959fbdb7d2460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D64959FBDB7D2460,
        GROUP_NAME,
        "count_javascript_0_9_d64959fbdb7d2460"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::space_run(args = (8usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::alternating(args = (10usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d64959fbdb7d2460)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d64959fbdb7d2460)]
    fn native_d64959fbdb7d2460(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d64959fbdb7d2460"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d64959fbdb7d2460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D64959FBDB7D2460, GROUP_NAME, "count_rust_0_9_d64959fbdb7d2460")]
    #[bench::empty(args = (0usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d64959fbdb7d2460)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d64959fbdb7d2460)]
    fn rust_d64959fbdb7d2460(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d64959fbdb7d2460"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d64959fbdb7d2460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D64959FBDB7D2460,
        GROUP_NAME,
        "count_rust_0_9_d64959fbdb7d2460"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d64959fbdb7d2460)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d64959fbdb7d2460)]
    fn reference_d64959fbdb7d2460(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d64959fbdb7d2460"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c7a5e3f9f9840c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C7A5E3F9F9840C2,
        GROUP_NAME,
        "count_javascript_a_z_s_a_5c7a5e3f9f9840c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c7a5e3f9f9840c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c7a5e3f9f9840c2)]
    fn native_5c7a5e3f9f9840c2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c7a5e3f9f9840c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c7a5e3f9f9840c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C7A5E3F9F9840C2,
        GROUP_NAME,
        "count_rust_a_z_s_a_5c7a5e3f9f9840c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c7a5e3f9f9840c2)]
    fn rust_5c7a5e3f9f9840c2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c7a5e3f9f9840c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c7a5e3f9f9840c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C7A5E3F9F9840C2,
        GROUP_NAME,
        "count_rust_a_z_s_a_5c7a5e3f9f9840c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c7a5e3f9f9840c2)]
    fn reference_5c7a5e3f9f9840c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c7a5e3f9f9840c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_785c03c3d3a30906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_785C03C3D3A30906,
        GROUP_NAME,
        "count_javascript_a_za_z0_9_785c03c3d3a30906"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::zero_run(args = (7usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::space_run(args = (8usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::newline_run(args = (9usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::alternating(args = (10usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_785c03c3d3a30906)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_785c03c3d3a30906)]
    fn native_785c03c3d3a30906(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_785c03c3d3a30906"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_785c03c3d3a30906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_785C03C3D3A30906,
        GROUP_NAME,
        "count_rust_a_za_z0_9_785c03c3d3a30906"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::space_run(args = (8usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::alternating(args = (10usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_785c03c3d3a30906)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_785c03c3d3a30906)]
    fn rust_785c03c3d3a30906(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_785c03c3d3a30906"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_785c03c3d3a30906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_785C03C3D3A30906,
        GROUP_NAME,
        "count_rust_a_za_z0_9_785c03c3d3a30906"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_785c03c3d3a30906)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_785c03c3d3a30906)]
    fn reference_785c03c3d3a30906(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_785c03c3d3a30906"
        );
        std::hint::black_box(result)
    }
    fn setup_native_769a957925f7dca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_769A957925F7DCA3,
        GROUP_NAME,
        "count_javascript_w_s_includes_s_769a957925f7dca3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_769a957925f7dca3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_769a957925f7dca3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_769a957925f7dca3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_769a957925f7dca3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_769a957925f7dca3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_769a957925f7dca3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_769a957925f7dca3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_769a957925f7dca3)]
    #[bench::space_run(args = (8usize), setup = setup_native_769a957925f7dca3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_769a957925f7dca3)]
    #[bench::alternating(args = (10usize), setup = setup_native_769a957925f7dca3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_769a957925f7dca3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_769a957925f7dca3)]
    fn native_769a957925f7dca3(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_769a957925f7dca3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_769a957925f7dca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_769A957925F7DCA3,
        GROUP_NAME,
        "count_rust_w_s_includes_s_769a957925f7dca3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_769a957925f7dca3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_769a957925f7dca3)]
    fn rust_769a957925f7dca3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_769a957925f7dca3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_769a957925f7dca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_769A957925F7DCA3,
        GROUP_NAME,
        "count_rust_w_s_includes_s_769a957925f7dca3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_769a957925f7dca3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_769a957925f7dca3)]
    fn reference_769a957925f7dca3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_769a957925f7dca3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0693e01fbc6c618e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0693E01FBC6C618E,
        GROUP_NAME,
        "count_javascript_d_w_0693e01fbc6c618e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0693e01fbc6c618e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0693e01fbc6c618e)]
    fn native_0693e01fbc6c618e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0693e01fbc6c618e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0693e01fbc6c618e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0693E01FBC6C618E, GROUP_NAME, "count_rust_d_w_0693e01fbc6c618e")]
    #[bench::empty(args = (0usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0693e01fbc6c618e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0693e01fbc6c618e)]
    fn rust_0693e01fbc6c618e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0693e01fbc6c618e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0693e01fbc6c618e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0693E01FBC6C618E,
        GROUP_NAME,
        "count_rust_d_w_0693e01fbc6c618e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0693e01fbc6c618e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0693e01fbc6c618e)]
    fn reference_0693e01fbc6c618e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0693e01fbc6c618e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc88a9203a66b856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC88A9203A66B856,
        GROUP_NAME,
        "count_javascript_s_d_bc88a9203a66b856"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc88a9203a66b856)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc88a9203a66b856)]
    fn native_bc88a9203a66b856(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc88a9203a66b856"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc88a9203a66b856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BC88A9203A66B856, GROUP_NAME, "count_rust_s_d_bc88a9203a66b856")]
    #[bench::empty(args = (0usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc88a9203a66b856)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc88a9203a66b856)]
    fn rust_bc88a9203a66b856(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc88a9203a66b856"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc88a9203a66b856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC88A9203A66B856,
        GROUP_NAME,
        "count_rust_s_d_bc88a9203a66b856"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc88a9203a66b856)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc88a9203a66b856)]
    fn reference_bc88a9203a66b856(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc88a9203a66b856"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c2c9ab618ba58f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C2C9AB618BA58F4,
        GROUP_NAME,
        "count_rust_a_z0_9_0c2c9ab618ba58f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c2c9ab618ba58f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c2c9ab618ba58f4)]
    fn rust_0c2c9ab618ba58f4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c2c9ab618ba58f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c2c9ab618ba58f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C2C9AB618BA58F4,
        GROUP_NAME,
        "count_rust_a_z0_9_0c2c9ab618ba58f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c2c9ab618ba58f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c2c9ab618ba58f4)]
    fn reference_0c2c9ab618ba58f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c2c9ab618ba58f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f85c391d2fb9045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F85C391D2FB9045,
        GROUP_NAME,
        "count_javascript_d_x_d_1f85c391d2fb9045"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f85c391d2fb9045)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f85c391d2fb9045)]
    fn native_1f85c391d2fb9045(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f85c391d2fb9045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f85c391d2fb9045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F85C391D2FB9045, GROUP_NAME, "count_rust_d_x_d_1f85c391d2fb9045")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f85c391d2fb9045)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f85c391d2fb9045)]
    fn rust_1f85c391d2fb9045(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f85c391d2fb9045"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f85c391d2fb9045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F85C391D2FB9045,
        GROUP_NAME,
        "count_rust_d_x_d_1f85c391d2fb9045"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f85c391d2fb9045)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f85c391d2fb9045)]
    fn reference_1f85c391d2fb9045(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f85c391d2fb9045"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a46b24c6fb60c575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A46B24C6FB60C575,
        GROUP_NAME,
        "count_javascript_pattern_a46b24c6fb60c575"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::space_run(args = (8usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::alternating(args = (10usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a46b24c6fb60c575)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a46b24c6fb60c575)]
    fn native_a46b24c6fb60c575(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a46b24c6fb60c575"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a46b24c6fb60c575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A46B24C6FB60C575,
        GROUP_NAME,
        "count_rust_pattern_a46b24c6fb60c575"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a46b24c6fb60c575)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a46b24c6fb60c575)]
    fn rust_a46b24c6fb60c575(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a46b24c6fb60c575"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a46b24c6fb60c575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A46B24C6FB60C575,
        GROUP_NAME,
        "count_rust_pattern_a46b24c6fb60c575"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a46b24c6fb60c575)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a46b24c6fb60c575)]
    fn reference_a46b24c6fb60c575(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a46b24c6fb60c575"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c33ac53847f05e4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C33AC53847F05E4D,
        GROUP_NAME,
        "count_javascript_d_d_c33ac53847f05e4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c33ac53847f05e4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c33ac53847f05e4d)]
    fn native_c33ac53847f05e4d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c33ac53847f05e4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c33ac53847f05e4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C33AC53847F05E4D, GROUP_NAME, "count_rust_d_d_c33ac53847f05e4d")]
    #[bench::empty(args = (0usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c33ac53847f05e4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c33ac53847f05e4d)]
    fn rust_c33ac53847f05e4d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c33ac53847f05e4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c33ac53847f05e4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C33AC53847F05E4D,
        GROUP_NAME,
        "count_rust_d_d_c33ac53847f05e4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c33ac53847f05e4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c33ac53847f05e4d)]
    fn reference_c33ac53847f05e4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c33ac53847f05e4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d50560a49bbf9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D50560A49BBF9E1,
        GROUP_NAME,
        "count_javascript_w_6d50560a49bbf9e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d50560a49bbf9e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d50560a49bbf9e1)]
    fn native_6d50560a49bbf9e1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d50560a49bbf9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d50560a49bbf9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6D50560A49BBF9E1, GROUP_NAME, "count_rust_w_6d50560a49bbf9e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d50560a49bbf9e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d50560a49bbf9e1)]
    fn rust_6d50560a49bbf9e1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d50560a49bbf9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d50560a49bbf9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D50560A49BBF9E1,
        GROUP_NAME,
        "count_rust_w_6d50560a49bbf9e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d50560a49bbf9e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d50560a49bbf9e1)]
    fn reference_6d50560a49bbf9e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d50560a49bbf9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf150756d3a0196a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF150756D3A0196A,
        GROUP_NAME,
        "count_javascript_w_cf150756d3a0196a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf150756d3a0196a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf150756d3a0196a)]
    fn native_cf150756d3a0196a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf150756d3a0196a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf150756d3a0196a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF150756D3A0196A, GROUP_NAME, "count_rust_w_cf150756d3a0196a")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf150756d3a0196a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf150756d3a0196a)]
    fn rust_cf150756d3a0196a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf150756d3a0196a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf150756d3a0196a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF150756D3A0196A,
        GROUP_NAME,
        "count_rust_w_cf150756d3a0196a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf150756d3a0196a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf150756d3a0196a)]
    fn reference_cf150756d3a0196a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf150756d3a0196a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_055dd9efa4e4445d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_055DD9EFA4E4445D,
        GROUP_NAME,
        "count_rust_pattern_055dd9efa4e4445d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_055dd9efa4e4445d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_055dd9efa4e4445d)]
    fn rust_055dd9efa4e4445d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_055dd9efa4e4445d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_055dd9efa4e4445d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_055DD9EFA4E4445D,
        GROUP_NAME,
        "count_rust_pattern_055dd9efa4e4445d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_055dd9efa4e4445d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_055dd9efa4e4445d)]
    fn reference_055dd9efa4e4445d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_055dd9efa4e4445d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9dc9f4ff28ed180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9DC9F4FF28ED180,
        GROUP_NAME,
        "count_javascript_w_b9dc9f4ff28ed180"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9dc9f4ff28ed180)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9dc9f4ff28ed180)]
    fn native_b9dc9f4ff28ed180(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9dc9f4ff28ed180"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9dc9f4ff28ed180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B9DC9F4FF28ED180, GROUP_NAME, "count_rust_w_b9dc9f4ff28ed180")]
    #[bench::empty(args = (0usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9dc9f4ff28ed180)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9dc9f4ff28ed180)]
    fn rust_b9dc9f4ff28ed180(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9dc9f4ff28ed180"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9dc9f4ff28ed180(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9DC9F4FF28ED180,
        GROUP_NAME,
        "count_rust_w_b9dc9f4ff28ed180"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9dc9f4ff28ed180)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9dc9f4ff28ed180)]
    fn reference_b9dc9f4ff28ed180(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9dc9f4ff28ed180"
        );
        std::hint::black_box(result)
    }
    fn setup_native_126c925b5c4d41c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_126C925B5C4D41C0,
        GROUP_NAME,
        "count_javascript_no_126c925b5c4d41c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_126c925b5c4d41c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_126c925b5c4d41c0)]
    fn native_126c925b5c4d41c0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_126c925b5c4d41c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_126c925b5c4d41c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_126C925B5C4D41C0, GROUP_NAME, "count_rust_no_126c925b5c4d41c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_126c925b5c4d41c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_126c925b5c4d41c0)]
    fn rust_126c925b5c4d41c0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_126c925b5c4d41c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_126c925b5c4d41c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_126C925B5C4D41C0,
        GROUP_NAME,
        "count_rust_no_126c925b5c4d41c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_126c925b5c4d41c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_126c925b5c4d41c0)]
    fn reference_126c925b5c4d41c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_126c925b5c4d41c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b164687356333036(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B164687356333036,
        GROUP_NAME,
        "count_rust_a_f0_9_40_b164687356333036"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b164687356333036)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b164687356333036)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b164687356333036)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b164687356333036)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b164687356333036)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b164687356333036)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b164687356333036)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b164687356333036)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b164687356333036)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b164687356333036)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b164687356333036)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b164687356333036)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b164687356333036)]
    fn rust_b164687356333036(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b164687356333036"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b164687356333036(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B164687356333036,
        GROUP_NAME,
        "count_rust_a_f0_9_40_b164687356333036"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b164687356333036)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b164687356333036)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b164687356333036)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b164687356333036)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b164687356333036)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b164687356333036)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b164687356333036)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b164687356333036)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b164687356333036)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b164687356333036)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b164687356333036)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b164687356333036)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b164687356333036)]
    fn reference_b164687356333036(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b164687356333036"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b753cc9e061f15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B753CC9E061F15C,
        GROUP_NAME,
        "count_javascript_w_1_25_8b753cc9e061f15c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b753cc9e061f15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b753cc9e061f15c)]
    fn native_8b753cc9e061f15c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b753cc9e061f15c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b753cc9e061f15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B753CC9E061F15C,
        GROUP_NAME,
        "count_rust_w_1_25_8b753cc9e061f15c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b753cc9e061f15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b753cc9e061f15c)]
    fn rust_8b753cc9e061f15c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b753cc9e061f15c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b753cc9e061f15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B753CC9E061F15C,
        GROUP_NAME,
        "count_rust_w_1_25_8b753cc9e061f15c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b753cc9e061f15c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b753cc9e061f15c)]
    fn reference_8b753cc9e061f15c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b753cc9e061f15c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ce7fdc040627ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CE7FDC040627DDF,
        GROUP_NAME,
        "count_javascript_w_d_2ce7fdc040627ddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ce7fdc040627ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ce7fdc040627ddf)]
    fn native_2ce7fdc040627ddf(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ce7fdc040627ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ce7fdc040627ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CE7FDC040627DDF, GROUP_NAME, "count_rust_w_d_2ce7fdc040627ddf")]
    #[bench::empty(args = (0usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ce7fdc040627ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ce7fdc040627ddf)]
    fn rust_2ce7fdc040627ddf(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ce7fdc040627ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ce7fdc040627ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CE7FDC040627DDF,
        GROUP_NAME,
        "count_rust_w_d_2ce7fdc040627ddf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ce7fdc040627ddf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ce7fdc040627ddf)]
    fn reference_2ce7fdc040627ddf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ce7fdc040627ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ac092e71bbc3615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AC092E71BBC3615,
        GROUP_NAME,
        "count_javascript_as_5ac092e71bbc3615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ac092e71bbc3615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ac092e71bbc3615)]
    fn native_5ac092e71bbc3615(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ac092e71bbc3615"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ac092e71bbc3615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5AC092E71BBC3615, GROUP_NAME, "count_rust_as_5ac092e71bbc3615")]
    #[bench::empty(args = (0usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ac092e71bbc3615)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ac092e71bbc3615)]
    fn rust_5ac092e71bbc3615(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ac092e71bbc3615"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ac092e71bbc3615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AC092E71BBC3615,
        GROUP_NAME,
        "count_rust_as_5ac092e71bbc3615"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ac092e71bbc3615)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ac092e71bbc3615)]
    fn reference_5ac092e71bbc3615(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ac092e71bbc3615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e55c49b02848b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E55C49B02848B9A,
        GROUP_NAME,
        "count_javascript_t_r_n_2e55c49b02848b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e55c49b02848b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e55c49b02848b9a)]
    fn native_2e55c49b02848b9a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e55c49b02848b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e55c49b02848b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E55C49B02848B9A, GROUP_NAME, "count_rust_t_r_n_2e55c49b02848b9a")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e55c49b02848b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e55c49b02848b9a)]
    fn rust_2e55c49b02848b9a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e55c49b02848b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e55c49b02848b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E55C49B02848B9A,
        GROUP_NAME,
        "count_rust_t_r_n_2e55c49b02848b9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e55c49b02848b9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e55c49b02848b9a)]
    fn reference_2e55c49b02848b9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e55c49b02848b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd46851072b34299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD46851072B34299,
        GROUP_NAME,
        "count_javascript_s_s_bd46851072b34299"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd46851072b34299)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd46851072b34299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd46851072b34299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd46851072b34299)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd46851072b34299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd46851072b34299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd46851072b34299)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd46851072b34299)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd46851072b34299)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd46851072b34299)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd46851072b34299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd46851072b34299)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd46851072b34299)]
    fn native_bd46851072b34299(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd46851072b34299"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd46851072b34299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BD46851072B34299, GROUP_NAME, "count_rust_s_s_bd46851072b34299")]
    #[bench::empty(args = (0usize), setup = setup_rust_bd46851072b34299)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd46851072b34299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd46851072b34299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd46851072b34299)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd46851072b34299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd46851072b34299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd46851072b34299)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd46851072b34299)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd46851072b34299)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd46851072b34299)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd46851072b34299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd46851072b34299)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd46851072b34299)]
    fn rust_bd46851072b34299(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd46851072b34299"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd46851072b34299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD46851072B34299,
        GROUP_NAME,
        "count_rust_s_s_bd46851072b34299"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd46851072b34299)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd46851072b34299)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd46851072b34299)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd46851072b34299)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd46851072b34299)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd46851072b34299)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd46851072b34299)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd46851072b34299)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd46851072b34299)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd46851072b34299)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd46851072b34299)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd46851072b34299)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd46851072b34299)]
    fn reference_bd46851072b34299(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd46851072b34299"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff121f33984fa493(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF121F33984FA493,
        GROUP_NAME,
        "count_javascript_s_ff121f33984fa493"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff121f33984fa493)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff121f33984fa493)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff121f33984fa493)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff121f33984fa493)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff121f33984fa493)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff121f33984fa493)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff121f33984fa493)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff121f33984fa493)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff121f33984fa493)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff121f33984fa493)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff121f33984fa493)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff121f33984fa493)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff121f33984fa493)]
    fn native_ff121f33984fa493(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff121f33984fa493"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff121f33984fa493(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FF121F33984FA493, GROUP_NAME, "count_rust_s_ff121f33984fa493")]
    #[bench::empty(args = (0usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff121f33984fa493)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff121f33984fa493)]
    fn rust_ff121f33984fa493(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff121f33984fa493"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff121f33984fa493(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF121F33984FA493,
        GROUP_NAME,
        "count_rust_s_ff121f33984fa493"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff121f33984fa493)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff121f33984fa493)]
    fn reference_ff121f33984fa493(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff121f33984fa493"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f1b085652fb8bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F1B085652FB8BB9,
        GROUP_NAME,
        "count_javascript_b_6f1b085652fb8bb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f1b085652fb8bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f1b085652fb8bb9)]
    fn native_6f1b085652fb8bb9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f1b085652fb8bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f1b085652fb8bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F1B085652FB8BB9, GROUP_NAME, "count_rust_b_6f1b085652fb8bb9")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f1b085652fb8bb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f1b085652fb8bb9)]
    fn rust_6f1b085652fb8bb9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f1b085652fb8bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f1b085652fb8bb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F1B085652FB8BB9,
        GROUP_NAME,
        "count_rust_b_6f1b085652fb8bb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f1b085652fb8bb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f1b085652fb8bb9)]
    fn reference_6f1b085652fb8bb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f1b085652fb8bb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbb0d133eafe6292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBB0D133EAFE6292,
        GROUP_NAME,
        "count_javascript_s_s_bbb0d133eafe6292"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbb0d133eafe6292)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbb0d133eafe6292)]
    fn native_bbb0d133eafe6292(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbb0d133eafe6292"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbb0d133eafe6292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BBB0D133EAFE6292, GROUP_NAME, "count_rust_s_s_bbb0d133eafe6292")]
    #[bench::empty(args = (0usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbb0d133eafe6292)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbb0d133eafe6292)]
    fn rust_bbb0d133eafe6292(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbb0d133eafe6292"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbb0d133eafe6292(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBB0D133EAFE6292,
        GROUP_NAME,
        "count_rust_s_s_bbb0d133eafe6292"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbb0d133eafe6292)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbb0d133eafe6292)]
    fn reference_bbb0d133eafe6292(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbb0d133eafe6292"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af4bf03d0f0050d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF4BF03D0F0050D2,
        GROUP_NAME,
        "count_javascript_f_d_af4bf03d0f0050d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af4bf03d0f0050d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af4bf03d0f0050d2)]
    fn native_af4bf03d0f0050d2(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af4bf03d0f0050d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af4bf03d0f0050d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AF4BF03D0F0050D2, GROUP_NAME, "count_rust_f_d_af4bf03d0f0050d2")]
    #[bench::empty(args = (0usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af4bf03d0f0050d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af4bf03d0f0050d2)]
    fn rust_af4bf03d0f0050d2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af4bf03d0f0050d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af4bf03d0f0050d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF4BF03D0F0050D2,
        GROUP_NAME,
        "count_rust_f_d_af4bf03d0f0050d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af4bf03d0f0050d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af4bf03d0f0050d2)]
    fn reference_af4bf03d0f0050d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af4bf03d0f0050d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_649952e200634f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_649952E200634F4F,
        GROUP_NAME,
        "count_javascript_from_649952e200634f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_649952e200634f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_649952e200634f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_649952e200634f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_649952e200634f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_649952e200634f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_649952e200634f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_649952e200634f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_649952e200634f4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_649952e200634f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_649952e200634f4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_649952e200634f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_649952e200634f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_649952e200634f4f)]
    fn native_649952e200634f4f(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_649952e200634f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_649952e200634f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_649952E200634F4F, GROUP_NAME, "count_rust_from_649952e200634f4f")]
    #[bench::empty(args = (0usize), setup = setup_rust_649952e200634f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_649952e200634f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_649952e200634f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_649952e200634f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_649952e200634f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_649952e200634f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_649952e200634f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_649952e200634f4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_649952e200634f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_649952e200634f4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_649952e200634f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_649952e200634f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_649952e200634f4f)]
    fn rust_649952e200634f4f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_649952e200634f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_649952e200634f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_649952E200634F4F,
        GROUP_NAME,
        "count_rust_from_649952e200634f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_649952e200634f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_649952e200634f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_649952e200634f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_649952e200634f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_649952e200634f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_649952e200634f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_649952e200634f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_649952e200634f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_649952e200634f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_649952e200634f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_649952e200634f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_649952e200634f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_649952e200634f4f)]
    fn reference_649952e200634f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_649952e200634f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ff39161b1d80689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FF39161B1D80689,
        GROUP_NAME,
        "count_javascript_s_charset_4ff39161b1d80689"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ff39161b1d80689)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ff39161b1d80689)]
    fn native_4ff39161b1d80689(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ff39161b1d80689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ff39161b1d80689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FF39161B1D80689,
        GROUP_NAME,
        "count_rust_s_charset_4ff39161b1d80689"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ff39161b1d80689)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ff39161b1d80689)]
    fn rust_4ff39161b1d80689(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ff39161b1d80689"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ff39161b1d80689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FF39161B1D80689,
        GROUP_NAME,
        "count_rust_s_charset_4ff39161b1d80689"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ff39161b1d80689)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ff39161b1d80689)]
    fn reference_4ff39161b1d80689(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ff39161b1d80689"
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
                criterion::BenchmarkId::new(NATIVE_0022276480F84084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0022276480f84084(regime);
                    bencher.iter(|| native_0022276480f84084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0022276480F84084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0022276480f84084(regime);
                    bencher.iter(|| rust_0022276480f84084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0022276480F84084.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0022276480f84084(regime);
                    bencher.iter(|| reference_0022276480f84084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEF37868D0C64C0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_def37868d0c64c0b(regime);
                    bencher.iter(|| native_def37868d0c64c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEF37868D0C64C0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_def37868d0c64c0b(regime);
                    bencher.iter(|| rust_def37868d0c64c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEF37868D0C64C0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_def37868d0c64c0b(regime);
                    bencher.iter(|| reference_def37868d0c64c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EE37790FDFBA710.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ee37790fdfba710(regime);
                    bencher.iter(|| native_1ee37790fdfba710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EE37790FDFBA710.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ee37790fdfba710(regime);
                    bencher.iter(|| rust_1ee37790fdfba710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EE37790FDFBA710.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ee37790fdfba710(regime);
                    bencher.iter(|| reference_1ee37790fdfba710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_737C29F7800A92BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_737c29f7800a92bb(regime);
                    bencher.iter(|| native_737c29f7800a92bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_737C29F7800A92BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_737c29f7800a92bb(regime);
                    bencher.iter(|| rust_737c29f7800a92bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_737C29F7800A92BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_737c29f7800a92bb(regime);
                    bencher.iter(|| reference_737c29f7800a92bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0C4FCBD5BF80D5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0c4fcbd5bf80d5b(regime);
                    bencher.iter(|| native_b0c4fcbd5bf80d5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0C4FCBD5BF80D5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0c4fcbd5bf80d5b(regime);
                    bencher.iter(|| rust_b0c4fcbd5bf80d5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0C4FCBD5BF80D5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0c4fcbd5bf80d5b(regime);
                    bencher.iter(|| reference_b0c4fcbd5bf80d5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D64959FBDB7D2460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d64959fbdb7d2460(regime);
                    bencher.iter(|| native_d64959fbdb7d2460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D64959FBDB7D2460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d64959fbdb7d2460(regime);
                    bencher.iter(|| rust_d64959fbdb7d2460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D64959FBDB7D2460.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d64959fbdb7d2460(regime);
                    bencher.iter(|| reference_d64959fbdb7d2460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C7A5E3F9F9840C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c7a5e3f9f9840c2(regime);
                    bencher.iter(|| native_5c7a5e3f9f9840c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C7A5E3F9F9840C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c7a5e3f9f9840c2(regime);
                    bencher.iter(|| rust_5c7a5e3f9f9840c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C7A5E3F9F9840C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c7a5e3f9f9840c2(regime);
                    bencher.iter(|| reference_5c7a5e3f9f9840c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_785C03C3D3A30906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_785c03c3d3a30906(regime);
                    bencher.iter(|| native_785c03c3d3a30906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_785C03C3D3A30906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_785c03c3d3a30906(regime);
                    bencher.iter(|| rust_785c03c3d3a30906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_785C03C3D3A30906.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_785c03c3d3a30906(regime);
                    bencher.iter(|| reference_785c03c3d3a30906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_769A957925F7DCA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_769a957925f7dca3(regime);
                    bencher.iter(|| native_769a957925f7dca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_769A957925F7DCA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_769a957925f7dca3(regime);
                    bencher.iter(|| rust_769a957925f7dca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_769A957925F7DCA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_769a957925f7dca3(regime);
                    bencher.iter(|| reference_769a957925f7dca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0693E01FBC6C618E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0693e01fbc6c618e(regime);
                    bencher.iter(|| native_0693e01fbc6c618e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0693E01FBC6C618E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0693e01fbc6c618e(regime);
                    bencher.iter(|| rust_0693e01fbc6c618e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0693E01FBC6C618E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0693e01fbc6c618e(regime);
                    bencher.iter(|| reference_0693e01fbc6c618e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC88A9203A66B856.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc88a9203a66b856(regime);
                    bencher.iter(|| native_bc88a9203a66b856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC88A9203A66B856.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc88a9203a66b856(regime);
                    bencher.iter(|| rust_bc88a9203a66b856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC88A9203A66B856.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc88a9203a66b856(regime);
                    bencher.iter(|| reference_bc88a9203a66b856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C2C9AB618BA58F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c2c9ab618ba58f4(regime);
                    bencher.iter(|| rust_0c2c9ab618ba58f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C2C9AB618BA58F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c2c9ab618ba58f4(regime);
                    bencher.iter(|| reference_0c2c9ab618ba58f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F85C391D2FB9045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f85c391d2fb9045(regime);
                    bencher.iter(|| native_1f85c391d2fb9045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F85C391D2FB9045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f85c391d2fb9045(regime);
                    bencher.iter(|| rust_1f85c391d2fb9045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F85C391D2FB9045.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f85c391d2fb9045(regime);
                    bencher.iter(|| reference_1f85c391d2fb9045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A46B24C6FB60C575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a46b24c6fb60c575(regime);
                    bencher.iter(|| native_a46b24c6fb60c575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A46B24C6FB60C575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a46b24c6fb60c575(regime);
                    bencher.iter(|| rust_a46b24c6fb60c575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A46B24C6FB60C575.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a46b24c6fb60c575(regime);
                    bencher.iter(|| reference_a46b24c6fb60c575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C33AC53847F05E4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c33ac53847f05e4d(regime);
                    bencher.iter(|| native_c33ac53847f05e4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C33AC53847F05E4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c33ac53847f05e4d(regime);
                    bencher.iter(|| rust_c33ac53847f05e4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C33AC53847F05E4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c33ac53847f05e4d(regime);
                    bencher.iter(|| reference_c33ac53847f05e4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D50560A49BBF9E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d50560a49bbf9e1(regime);
                    bencher.iter(|| native_6d50560a49bbf9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D50560A49BBF9E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d50560a49bbf9e1(regime);
                    bencher.iter(|| rust_6d50560a49bbf9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D50560A49BBF9E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d50560a49bbf9e1(regime);
                    bencher.iter(|| reference_6d50560a49bbf9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF150756D3A0196A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf150756d3a0196a(regime);
                    bencher.iter(|| native_cf150756d3a0196a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF150756D3A0196A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf150756d3a0196a(regime);
                    bencher.iter(|| rust_cf150756d3a0196a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF150756D3A0196A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf150756d3a0196a(regime);
                    bencher.iter(|| reference_cf150756d3a0196a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_055DD9EFA4E4445D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_055dd9efa4e4445d(regime);
                    bencher.iter(|| rust_055dd9efa4e4445d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_055DD9EFA4E4445D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_055dd9efa4e4445d(regime);
                    bencher.iter(|| reference_055dd9efa4e4445d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9DC9F4FF28ED180.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9dc9f4ff28ed180(regime);
                    bencher.iter(|| native_b9dc9f4ff28ed180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9DC9F4FF28ED180.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9dc9f4ff28ed180(regime);
                    bencher.iter(|| rust_b9dc9f4ff28ed180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9DC9F4FF28ED180.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9dc9f4ff28ed180(regime);
                    bencher.iter(|| reference_b9dc9f4ff28ed180(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_126C925B5C4D41C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_126c925b5c4d41c0(regime);
                    bencher.iter(|| native_126c925b5c4d41c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_126C925B5C4D41C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_126c925b5c4d41c0(regime);
                    bencher.iter(|| rust_126c925b5c4d41c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_126C925B5C4D41C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_126c925b5c4d41c0(regime);
                    bencher.iter(|| reference_126c925b5c4d41c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B164687356333036.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b164687356333036(regime);
                    bencher.iter(|| rust_b164687356333036(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B164687356333036.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b164687356333036(regime);
                    bencher.iter(|| reference_b164687356333036(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B753CC9E061F15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b753cc9e061f15c(regime);
                    bencher.iter(|| native_8b753cc9e061f15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B753CC9E061F15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b753cc9e061f15c(regime);
                    bencher.iter(|| rust_8b753cc9e061f15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B753CC9E061F15C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b753cc9e061f15c(regime);
                    bencher.iter(|| reference_8b753cc9e061f15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CE7FDC040627DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ce7fdc040627ddf(regime);
                    bencher.iter(|| native_2ce7fdc040627ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CE7FDC040627DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ce7fdc040627ddf(regime);
                    bencher.iter(|| rust_2ce7fdc040627ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CE7FDC040627DDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ce7fdc040627ddf(regime);
                    bencher.iter(|| reference_2ce7fdc040627ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AC092E71BBC3615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ac092e71bbc3615(regime);
                    bencher.iter(|| native_5ac092e71bbc3615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AC092E71BBC3615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ac092e71bbc3615(regime);
                    bencher.iter(|| rust_5ac092e71bbc3615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AC092E71BBC3615.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ac092e71bbc3615(regime);
                    bencher.iter(|| reference_5ac092e71bbc3615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E55C49B02848B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e55c49b02848b9a(regime);
                    bencher.iter(|| native_2e55c49b02848b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E55C49B02848B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e55c49b02848b9a(regime);
                    bencher.iter(|| rust_2e55c49b02848b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E55C49B02848B9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e55c49b02848b9a(regime);
                    bencher.iter(|| reference_2e55c49b02848b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD46851072B34299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd46851072b34299(regime);
                    bencher.iter(|| native_bd46851072b34299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD46851072B34299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd46851072b34299(regime);
                    bencher.iter(|| rust_bd46851072b34299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD46851072B34299.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd46851072b34299(regime);
                    bencher.iter(|| reference_bd46851072b34299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF121F33984FA493.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff121f33984fa493(regime);
                    bencher.iter(|| native_ff121f33984fa493(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF121F33984FA493.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff121f33984fa493(regime);
                    bencher.iter(|| rust_ff121f33984fa493(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF121F33984FA493.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff121f33984fa493(regime);
                    bencher.iter(|| reference_ff121f33984fa493(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F1B085652FB8BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f1b085652fb8bb9(regime);
                    bencher.iter(|| native_6f1b085652fb8bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F1B085652FB8BB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f1b085652fb8bb9(regime);
                    bencher.iter(|| rust_6f1b085652fb8bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F1B085652FB8BB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f1b085652fb8bb9(regime);
                    bencher.iter(|| reference_6f1b085652fb8bb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBB0D133EAFE6292.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbb0d133eafe6292(regime);
                    bencher.iter(|| native_bbb0d133eafe6292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBB0D133EAFE6292.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbb0d133eafe6292(regime);
                    bencher.iter(|| rust_bbb0d133eafe6292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBB0D133EAFE6292.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbb0d133eafe6292(regime);
                    bencher.iter(|| reference_bbb0d133eafe6292(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF4BF03D0F0050D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af4bf03d0f0050d2(regime);
                    bencher.iter(|| native_af4bf03d0f0050d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF4BF03D0F0050D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af4bf03d0f0050d2(regime);
                    bencher.iter(|| rust_af4bf03d0f0050d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF4BF03D0F0050D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af4bf03d0f0050d2(regime);
                    bencher.iter(|| reference_af4bf03d0f0050d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_649952E200634F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_649952e200634f4f(regime);
                    bencher.iter(|| native_649952e200634f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_649952E200634F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_649952e200634f4f(regime);
                    bencher.iter(|| rust_649952e200634f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_649952E200634F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_649952e200634f4f(regime);
                    bencher.iter(|| reference_649952e200634f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FF39161B1D80689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ff39161b1d80689(regime);
                    bencher.iter(|| native_4ff39161b1d80689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FF39161B1D80689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ff39161b1d80689(regime);
                    bencher.iter(|| rust_4ff39161b1d80689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FF39161B1D80689.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ff39161b1d80689(regime);
                    bencher.iter(|| reference_4ff39161b1d80689(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0022276480F84084 , RUST_0022276480F84084 , REFERENCE_0022276480F84084 , NATIVE_DEF37868D0C64C0B , RUST_DEF37868D0C64C0B , REFERENCE_DEF37868D0C64C0B , NATIVE_1EE37790FDFBA710 , RUST_1EE37790FDFBA710 , REFERENCE_1EE37790FDFBA710 , NATIVE_737C29F7800A92BB , RUST_737C29F7800A92BB , REFERENCE_737C29F7800A92BB , NATIVE_B0C4FCBD5BF80D5B , RUST_B0C4FCBD5BF80D5B , REFERENCE_B0C4FCBD5BF80D5B , NATIVE_D64959FBDB7D2460 , RUST_D64959FBDB7D2460 , REFERENCE_D64959FBDB7D2460 , NATIVE_5C7A5E3F9F9840C2 , RUST_5C7A5E3F9F9840C2 , REFERENCE_5C7A5E3F9F9840C2 , NATIVE_785C03C3D3A30906 , RUST_785C03C3D3A30906 , REFERENCE_785C03C3D3A30906 , NATIVE_769A957925F7DCA3 , RUST_769A957925F7DCA3 , REFERENCE_769A957925F7DCA3 , NATIVE_0693E01FBC6C618E , RUST_0693E01FBC6C618E , REFERENCE_0693E01FBC6C618E , NATIVE_BC88A9203A66B856 , RUST_BC88A9203A66B856 , REFERENCE_BC88A9203A66B856 , RUST_0C2C9AB618BA58F4 , REFERENCE_0C2C9AB618BA58F4 , NATIVE_1F85C391D2FB9045 , RUST_1F85C391D2FB9045 , REFERENCE_1F85C391D2FB9045 , NATIVE_A46B24C6FB60C575 , RUST_A46B24C6FB60C575 , REFERENCE_A46B24C6FB60C575 , NATIVE_C33AC53847F05E4D , RUST_C33AC53847F05E4D , REFERENCE_C33AC53847F05E4D , NATIVE_6D50560A49BBF9E1 , RUST_6D50560A49BBF9E1 , REFERENCE_6D50560A49BBF9E1 , NATIVE_CF150756D3A0196A , RUST_CF150756D3A0196A , REFERENCE_CF150756D3A0196A , RUST_055DD9EFA4E4445D , REFERENCE_055DD9EFA4E4445D , NATIVE_B9DC9F4FF28ED180 , RUST_B9DC9F4FF28ED180 , REFERENCE_B9DC9F4FF28ED180 , NATIVE_126C925B5C4D41C0 , RUST_126C925B5C4D41C0 , REFERENCE_126C925B5C4D41C0 , RUST_B164687356333036 , REFERENCE_B164687356333036 , NATIVE_8B753CC9E061F15C , RUST_8B753CC9E061F15C , REFERENCE_8B753CC9E061F15C , NATIVE_2CE7FDC040627DDF , RUST_2CE7FDC040627DDF , REFERENCE_2CE7FDC040627DDF , NATIVE_5AC092E71BBC3615 , RUST_5AC092E71BBC3615 , REFERENCE_5AC092E71BBC3615 , NATIVE_2E55C49B02848B9A , RUST_2E55C49B02848B9A , REFERENCE_2E55C49B02848B9A , NATIVE_BD46851072B34299 , RUST_BD46851072B34299 , REFERENCE_BD46851072B34299 , NATIVE_FF121F33984FA493 , RUST_FF121F33984FA493 , REFERENCE_FF121F33984FA493 , NATIVE_6F1B085652FB8BB9 , RUST_6F1B085652FB8BB9 , REFERENCE_6F1B085652FB8BB9 , NATIVE_BBB0D133EAFE6292 , RUST_BBB0D133EAFE6292 , REFERENCE_BBB0D133EAFE6292 , NATIVE_AF4BF03D0F0050D2 , RUST_AF4BF03D0F0050D2 , REFERENCE_AF4BF03D0F0050D2 , NATIVE_649952E200634F4F , RUST_649952E200634F4F , REFERENCE_649952E200634F4F , NATIVE_4FF39161B1D80689 , RUST_4FF39161B1D80689 , REFERENCE_4FF39161B1D80689] , } , } ,);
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
