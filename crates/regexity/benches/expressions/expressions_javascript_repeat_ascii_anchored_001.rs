//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^[0-9]+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[0-9]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-zA-Z0-9_.%-]+$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-zA-Z0-9_.%-]+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-z0-9]+$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-z0-9]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-zA-Z]+$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-f0-9]+$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-f0-9]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-zA-Z_0-9-+:*]+$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-zA-Z_0-9-+:*]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[!#$%&'*+\\-.^_`|~0-9A-Za-z]+$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[!#$%&'*+\\-.^_`|~0-9A-Za-z]+$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[0-9.xXa-fA-F]+$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[0-9.xXa-fA-F]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^[-_a-zA-Z0-9^`|~,!#$%&'*+.]+$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[-_a-zA-Z0-9^`|~,!#$%&'*+.]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[0-9A-Z-]+$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[0-9A-Z-]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[gimsuy]+$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[gimsuy]+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[0-9a-fA-F]+$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[0-9a-fA-F]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-zA-Z0-9_]+$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-zA-Z0-9_]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[ \\t\\n\\r\\f]+$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[ \\t\\n\\r\\f]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-zA-Z0-9-_%/.]+$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-zA-Z0-9-_%/.]+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z]+$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z]+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[a-z-]+$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[a-z-]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z\\-]+$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z\\-]+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[A-Z0-9_]+$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[A-Z0-9_]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[a-zA-Z_0-9-]+$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-zA-Z_0-9-]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-z0-9-]+ ", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-z0-9-]+ ", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[A-Z]+ ", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[A-Z]+ ", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-z]+=", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-z]+=", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-z]+:", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-z]+:", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^ {2,}", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^ {2,}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\/+", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\/+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\/{2,}", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\/{2,}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\n+", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\n+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\t+", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\t+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^ +", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^ +", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^-+", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^-+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^0+", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^0+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11044usize,
        id: "0fe00413318952bc",
        pattern: "^[0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 11531usize,
        id: "2a761d3e993bbc49",
        pattern: "^[a-zA-Z0-9_.%-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/candidate.ts",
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
        index: 11462usize,
        id: "2fc9ae114070ffec",
        pattern: "^[a-z0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/env.ts",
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
        index: 11552usize,
        id: "3193306567eaee06",
        pattern: "^[a-zA-Z]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/common/CustomQueryHandler.ts",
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
        index: 11422usize,
        id: "38a7d83f358b2c58",
        pattern: "^[a-f0-9]+$",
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
        index: 11597usize,
        id: "3cc975cae2b24e61",
        pattern: "^[a-zA-Z_0-9-+:*]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/selectorParser.ts",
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
        index: 10932usize,
        id: "3db201fa55e93a29",
        pattern: "^[!#$%&'*+\\-.^_`|~0-9A-Za-z]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/AxiosHeaders.js",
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
        index: 11025usize,
        id: "3f66fff260ea6ad6",
        pattern: "^[0-9.xXa-fA-F]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 11004usize,
        id: "5e3ca9353b4b0ae1",
        pattern: "^[-_a-zA-Z0-9^`|~,!#$%&'*+.]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/AxiosHeaders.js",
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
        index: 11032usize,
        id: "69cd81a2c3c5901d",
        pattern: "^[0-9A-Z-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/lane/index.ts",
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
        index: 11675usize,
        id: "6d51e1caa2755490",
        pattern: "^[gimsuy]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unexpected-multiline.js",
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
        index: 11083usize,
        id: "6ffd4f82d5d2183c",
        pattern: "^[0-9a-fA-F]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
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
        index: 11540usize,
        id: "7d4fe7326573af2b",
        pattern: "^[a-zA-Z0-9_]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-constraints/sources/constraintUtils.ts",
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
        index: 10910usize,
        id: "8b012e22b94b6058",
        pattern: "^[ \\t\\n\\r\\f]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 11495usize,
        id: "9d131d1d76ac59be",
        pattern: "^[a-zA-Z0-9-_%/.]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/compat/apply-config-to-theme.ts",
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
        index: 11615usize,
        id: "c182f89fdb221836",
        pattern: "^[a-z]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/linter/esquery.js",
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
        index: 11433usize,
        id: "cd40eb33b3966943",
        pattern: "^[a-z-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 11545usize,
        id: "cf888f739484e0eb",
        pattern: "^[a-zA-Z\\-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/sitemap/src/schema.ts",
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
        index: 11151usize,
        id: "d1420c579ae4ba7b",
        pattern: "^[A-Z0-9_]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/env/schema.ts",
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
        index: 11598usize,
        id: "e7f5c23ff16ed44e",
        pattern: "^[a-zA-Z_0-9-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/selectors.ts",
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
        index: 11441usize,
        id: "3a9914b4c1310881",
        pattern: "^[a-z0-9-]+ ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ExternalModuleFactoryPlugin.js",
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
        index: 11155usize,
        id: "7f5dcea7b3ed1102",
        pattern: "^[A-Z]+ ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/network/auth-header/src/getAuthHeadersFromConfig.ts",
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
        index: 11621usize,
        id: "c182f19fdb220c51",
        pattern: "^[a-z]+=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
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
        index: 11620usize,
        id: "c182f29fdb220e04",
        pattern: "^[a-z]+:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm/sources/npmConfigUtils.ts",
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
        index: 8601usize,
        id: "17785d29806bda11",
        pattern: "^ {2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/getIndentString.ts",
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
        index: 11815usize,
        id: "28b3764e5799fb89",
        pattern: "^\\/+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/combineURLs.js",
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
        index: 11848usize,
        id: "28c7a684d0104eee",
        pattern: "^\\/{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/path.ts",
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
        index: 12004usize,
        id: "2990564e58559ec0",
        pattern: "^\\n+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/printer-glimmer.js",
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
        index: 12292usize,
        id: "29b2564e58728526",
        pattern: "^\\t+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/getCodeFrame.ts",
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
        index: 8594usize,
        id: "c2a9491a125b6128",
        pattern: "^ +",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/getIndentString.ts",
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
        index: 10300usize,
        id: "c2ceb11a127b2e1d",
        pattern: "^-+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 10492usize,
        id: "c2dfa91a128993b8",
        pattern: "^0+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
    fn setup_rust_0fe00413318952bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0FE00413318952BC, GROUP_NAME, "count_rust_0_9_0fe00413318952bc")]
    #[bench::empty(args = (0usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fe00413318952bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fe00413318952bc)]
    fn rust_0fe00413318952bc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fe00413318952bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fe00413318952bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FE00413318952BC,
        GROUP_NAME,
        "count_rust_0_9_0fe00413318952bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fe00413318952bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fe00413318952bc)]
    fn reference_0fe00413318952bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fe00413318952bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a761d3e993bbc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A761D3E993BBC49,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2a761d3e993bbc49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a761d3e993bbc49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a761d3e993bbc49)]
    fn rust_2a761d3e993bbc49(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a761d3e993bbc49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a761d3e993bbc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A761D3E993BBC49,
        GROUP_NAME,
        "count_rust_a_za_z0_9_2a761d3e993bbc49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a761d3e993bbc49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a761d3e993bbc49)]
    fn reference_2a761d3e993bbc49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a761d3e993bbc49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fc9ae114070ffec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FC9AE114070FFEC,
        GROUP_NAME,
        "count_rust_a_z0_9_2fc9ae114070ffec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fc9ae114070ffec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fc9ae114070ffec)]
    fn rust_2fc9ae114070ffec(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fc9ae114070ffec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fc9ae114070ffec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FC9AE114070FFEC,
        GROUP_NAME,
        "count_rust_a_z0_9_2fc9ae114070ffec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fc9ae114070ffec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fc9ae114070ffec)]
    fn reference_2fc9ae114070ffec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fc9ae114070ffec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3193306567eaee06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3193306567EAEE06,
        GROUP_NAME,
        "count_rust_a_za_z_3193306567eaee06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3193306567eaee06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3193306567eaee06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3193306567eaee06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3193306567eaee06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3193306567eaee06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3193306567eaee06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3193306567eaee06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3193306567eaee06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3193306567eaee06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3193306567eaee06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3193306567eaee06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3193306567eaee06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3193306567eaee06)]
    fn rust_3193306567eaee06(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3193306567eaee06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3193306567eaee06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3193306567EAEE06,
        GROUP_NAME,
        "count_rust_a_za_z_3193306567eaee06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3193306567eaee06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3193306567eaee06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3193306567eaee06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3193306567eaee06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3193306567eaee06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3193306567eaee06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3193306567eaee06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3193306567eaee06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3193306567eaee06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3193306567eaee06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3193306567eaee06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3193306567eaee06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3193306567eaee06)]
    fn reference_3193306567eaee06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3193306567eaee06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38a7d83f358b2c58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38A7D83F358B2C58,
        GROUP_NAME,
        "count_rust_a_f0_9_38a7d83f358b2c58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38a7d83f358b2c58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38a7d83f358b2c58)]
    fn rust_38a7d83f358b2c58(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38a7d83f358b2c58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38a7d83f358b2c58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38A7D83F358B2C58,
        GROUP_NAME,
        "count_rust_a_f0_9_38a7d83f358b2c58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38a7d83f358b2c58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38a7d83f358b2c58)]
    fn reference_38a7d83f358b2c58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38a7d83f358b2c58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cc975cae2b24e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CC975CAE2B24E61,
        GROUP_NAME,
        "count_rust_a_za_z_0_3cc975cae2b24e61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cc975cae2b24e61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cc975cae2b24e61)]
    fn rust_3cc975cae2b24e61(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cc975cae2b24e61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cc975cae2b24e61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CC975CAE2B24E61,
        GROUP_NAME,
        "count_rust_a_za_z_0_3cc975cae2b24e61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cc975cae2b24e61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cc975cae2b24e61)]
    fn reference_3cc975cae2b24e61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cc975cae2b24e61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3db201fa55e93a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DB201FA55E93A29,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3db201fa55e93a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3db201fa55e93a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3db201fa55e93a29)]
    fn rust_3db201fa55e93a29(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3db201fa55e93a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db201fa55e93a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB201FA55E93A29,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3db201fa55e93a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db201fa55e93a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db201fa55e93a29)]
    fn reference_3db201fa55e93a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db201fa55e93a29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f66fff260ea6ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F66FFF260EA6AD6,
        GROUP_NAME,
        "count_rust_0_9_xxa_fa_3f66fff260ea6ad6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f66fff260ea6ad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f66fff260ea6ad6)]
    fn rust_3f66fff260ea6ad6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f66fff260ea6ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f66fff260ea6ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F66FFF260EA6AD6,
        GROUP_NAME,
        "count_rust_0_9_xxa_fa_3f66fff260ea6ad6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f66fff260ea6ad6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f66fff260ea6ad6)]
    fn reference_3f66fff260ea6ad6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f66fff260ea6ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e3ca9353b4b0ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E3CA9353B4B0AE1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5e3ca9353b4b0ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e3ca9353b4b0ae1)]
    fn rust_5e3ca9353b4b0ae1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e3ca9353b4b0ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e3ca9353b4b0ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E3CA9353B4B0AE1,
        GROUP_NAME,
        "count_rust_a_za_z0_9_5e3ca9353b4b0ae1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e3ca9353b4b0ae1)]
    fn reference_5e3ca9353b4b0ae1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e3ca9353b4b0ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69cd81a2c3c5901d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69CD81A2C3C5901D,
        GROUP_NAME,
        "count_rust_0_9a_z_69cd81a2c3c5901d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69cd81a2c3c5901d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69cd81a2c3c5901d)]
    fn rust_69cd81a2c3c5901d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69cd81a2c3c5901d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69cd81a2c3c5901d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69CD81A2C3C5901D,
        GROUP_NAME,
        "count_rust_0_9a_z_69cd81a2c3c5901d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69cd81a2c3c5901d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69cd81a2c3c5901d)]
    fn reference_69cd81a2c3c5901d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69cd81a2c3c5901d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d51e1caa2755490(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D51E1CAA2755490,
        GROUP_NAME,
        "count_rust_gimsuy_6d51e1caa2755490"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d51e1caa2755490)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d51e1caa2755490)]
    fn rust_6d51e1caa2755490(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d51e1caa2755490"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d51e1caa2755490(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D51E1CAA2755490,
        GROUP_NAME,
        "count_rust_gimsuy_6d51e1caa2755490"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d51e1caa2755490)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d51e1caa2755490)]
    fn reference_6d51e1caa2755490(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d51e1caa2755490"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ffd4f82d5d2183c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FFD4F82D5D2183C,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_6ffd4f82d5d2183c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ffd4f82d5d2183c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ffd4f82d5d2183c)]
    fn rust_6ffd4f82d5d2183c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ffd4f82d5d2183c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ffd4f82d5d2183c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FFD4F82D5D2183C,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_6ffd4f82d5d2183c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ffd4f82d5d2183c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ffd4f82d5d2183c)]
    fn reference_6ffd4f82d5d2183c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ffd4f82d5d2183c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d4fe7326573af2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D4FE7326573AF2B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7d4fe7326573af2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d4fe7326573af2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d4fe7326573af2b)]
    fn rust_7d4fe7326573af2b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d4fe7326573af2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d4fe7326573af2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D4FE7326573AF2B,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7d4fe7326573af2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d4fe7326573af2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d4fe7326573af2b)]
    fn reference_7d4fe7326573af2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d4fe7326573af2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b012e22b94b6058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B012E22B94B6058,
        GROUP_NAME,
        "count_rust_t_n_r_f_8b012e22b94b6058"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b012e22b94b6058)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b012e22b94b6058)]
    fn rust_8b012e22b94b6058(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b012e22b94b6058"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b012e22b94b6058(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B012E22B94B6058,
        GROUP_NAME,
        "count_rust_t_n_r_f_8b012e22b94b6058"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b012e22b94b6058)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b012e22b94b6058)]
    fn reference_8b012e22b94b6058(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b012e22b94b6058"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d131d1d76ac59be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D131D1D76AC59BE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9d131d1d76ac59be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d131d1d76ac59be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d131d1d76ac59be)]
    fn rust_9d131d1d76ac59be(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d131d1d76ac59be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d131d1d76ac59be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D131D1D76AC59BE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9d131d1d76ac59be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d131d1d76ac59be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d131d1d76ac59be)]
    fn reference_9d131d1d76ac59be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d131d1d76ac59be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c182f89fdb221836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C182F89FDB221836, GROUP_NAME, "count_rust_a_z_c182f89fdb221836")]
    #[bench::empty(args = (0usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c182f89fdb221836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c182f89fdb221836)]
    fn rust_c182f89fdb221836(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c182f89fdb221836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c182f89fdb221836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C182F89FDB221836,
        GROUP_NAME,
        "count_rust_a_z_c182f89fdb221836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c182f89fdb221836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c182f89fdb221836)]
    fn reference_c182f89fdb221836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c182f89fdb221836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd40eb33b3966943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CD40EB33B3966943, GROUP_NAME, "count_rust_a_z_cd40eb33b3966943")]
    #[bench::empty(args = (0usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd40eb33b3966943)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd40eb33b3966943)]
    fn rust_cd40eb33b3966943(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd40eb33b3966943"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd40eb33b3966943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD40EB33B3966943,
        GROUP_NAME,
        "count_rust_a_z_cd40eb33b3966943"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd40eb33b3966943)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd40eb33b3966943)]
    fn reference_cd40eb33b3966943(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd40eb33b3966943"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf888f739484e0eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF888F739484E0EB,
        GROUP_NAME,
        "count_rust_a_za_z_cf888f739484e0eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf888f739484e0eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf888f739484e0eb)]
    fn rust_cf888f739484e0eb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf888f739484e0eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf888f739484e0eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF888F739484E0EB,
        GROUP_NAME,
        "count_rust_a_za_z_cf888f739484e0eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf888f739484e0eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf888f739484e0eb)]
    fn reference_cf888f739484e0eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf888f739484e0eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1420c579ae4ba7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1420C579AE4BA7B,
        GROUP_NAME,
        "count_rust_a_z0_9_d1420c579ae4ba7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1420c579ae4ba7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1420c579ae4ba7b)]
    fn rust_d1420c579ae4ba7b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1420c579ae4ba7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1420c579ae4ba7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1420C579AE4BA7B,
        GROUP_NAME,
        "count_rust_a_z0_9_d1420c579ae4ba7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1420c579ae4ba7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1420c579ae4ba7b)]
    fn reference_d1420c579ae4ba7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1420c579ae4ba7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7f5c23ff16ed44e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7F5C23FF16ED44E,
        GROUP_NAME,
        "count_rust_a_za_z_0_e7f5c23ff16ed44e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7f5c23ff16ed44e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7f5c23ff16ed44e)]
    fn rust_e7f5c23ff16ed44e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7f5c23ff16ed44e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7f5c23ff16ed44e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7F5C23FF16ED44E,
        GROUP_NAME,
        "count_rust_a_za_z_0_e7f5c23ff16ed44e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7f5c23ff16ed44e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7f5c23ff16ed44e)]
    fn reference_e7f5c23ff16ed44e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7f5c23ff16ed44e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a9914b4c1310881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A9914B4C1310881,
        GROUP_NAME,
        "count_rust_a_z0_9_3a9914b4c1310881"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a9914b4c1310881)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a9914b4c1310881)]
    fn rust_3a9914b4c1310881(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a9914b4c1310881"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a9914b4c1310881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A9914B4C1310881,
        GROUP_NAME,
        "count_rust_a_z0_9_3a9914b4c1310881"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a9914b4c1310881)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a9914b4c1310881)]
    fn reference_3a9914b4c1310881(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a9914b4c1310881"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f5dcea7b3ed1102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F5DCEA7B3ED1102, GROUP_NAME, "count_rust_a_z_7f5dcea7b3ed1102")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f5dcea7b3ed1102)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f5dcea7b3ed1102)]
    fn rust_7f5dcea7b3ed1102(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f5dcea7b3ed1102"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f5dcea7b3ed1102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F5DCEA7B3ED1102,
        GROUP_NAME,
        "count_rust_a_z_7f5dcea7b3ed1102"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f5dcea7b3ed1102)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f5dcea7b3ed1102)]
    fn reference_7f5dcea7b3ed1102(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f5dcea7b3ed1102"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c182f19fdb220c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C182F19FDB220C51, GROUP_NAME, "count_rust_a_z_c182f19fdb220c51")]
    #[bench::empty(args = (0usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c182f19fdb220c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c182f19fdb220c51)]
    fn rust_c182f19fdb220c51(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c182f19fdb220c51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c182f19fdb220c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C182F19FDB220C51,
        GROUP_NAME,
        "count_rust_a_z_c182f19fdb220c51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c182f19fdb220c51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c182f19fdb220c51)]
    fn reference_c182f19fdb220c51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c182f19fdb220c51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c182f29fdb220e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C182F29FDB220E04, GROUP_NAME, "count_rust_a_z_c182f29fdb220e04")]
    #[bench::empty(args = (0usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c182f29fdb220e04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c182f29fdb220e04)]
    fn rust_c182f29fdb220e04(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c182f29fdb220e04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c182f29fdb220e04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C182F29FDB220E04,
        GROUP_NAME,
        "count_rust_a_z_c182f29fdb220e04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c182f29fdb220e04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c182f29fdb220e04)]
    fn reference_c182f29fdb220e04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c182f29fdb220e04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17785d29806bda11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_17785D29806BDA11, GROUP_NAME, "count_rust_2_17785d29806bda11")]
    #[bench::empty(args = (0usize), setup = setup_rust_17785d29806bda11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17785d29806bda11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17785d29806bda11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17785d29806bda11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17785d29806bda11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17785d29806bda11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17785d29806bda11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17785d29806bda11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17785d29806bda11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17785d29806bda11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17785d29806bda11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17785d29806bda11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17785d29806bda11)]
    fn rust_17785d29806bda11(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17785d29806bda11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17785d29806bda11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17785D29806BDA11,
        GROUP_NAME,
        "count_rust_2_17785d29806bda11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17785d29806bda11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17785d29806bda11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17785d29806bda11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17785d29806bda11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17785d29806bda11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17785d29806bda11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17785d29806bda11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17785d29806bda11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17785d29806bda11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17785d29806bda11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17785d29806bda11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17785d29806bda11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17785d29806bda11)]
    fn reference_17785d29806bda11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17785d29806bda11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28b3764e5799fb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28B3764E5799FB89,
        GROUP_NAME,
        "count_rust_pattern_28b3764e5799fb89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28b3764e5799fb89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28b3764e5799fb89)]
    fn rust_28b3764e5799fb89(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28b3764e5799fb89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28b3764e5799fb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28B3764E5799FB89,
        GROUP_NAME,
        "count_rust_pattern_28b3764e5799fb89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28b3764e5799fb89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28b3764e5799fb89)]
    fn reference_28b3764e5799fb89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28b3764e5799fb89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28c7a684d0104eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_28C7A684D0104EEE, GROUP_NAME, "count_rust_2_28c7a684d0104eee")]
    #[bench::empty(args = (0usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28c7a684d0104eee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28c7a684d0104eee)]
    fn rust_28c7a684d0104eee(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28c7a684d0104eee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28c7a684d0104eee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28C7A684D0104EEE,
        GROUP_NAME,
        "count_rust_2_28c7a684d0104eee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28c7a684d0104eee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28c7a684d0104eee)]
    fn reference_28c7a684d0104eee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28c7a684d0104eee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2990564e58559ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2990564E58559EC0, GROUP_NAME, "count_rust_n_2990564e58559ec0")]
    #[bench::empty(args = (0usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2990564e58559ec0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2990564e58559ec0)]
    fn rust_2990564e58559ec0(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2990564e58559ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2990564e58559ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2990564E58559EC0,
        GROUP_NAME,
        "count_rust_n_2990564e58559ec0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2990564e58559ec0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2990564e58559ec0)]
    fn reference_2990564e58559ec0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2990564e58559ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29b2564e58728526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29B2564E58728526, GROUP_NAME, "count_rust_t_29b2564e58728526")]
    #[bench::empty(args = (0usize), setup = setup_rust_29b2564e58728526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29b2564e58728526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29b2564e58728526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29b2564e58728526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29b2564e58728526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29b2564e58728526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29b2564e58728526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29b2564e58728526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29b2564e58728526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29b2564e58728526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29b2564e58728526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29b2564e58728526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29b2564e58728526)]
    fn rust_29b2564e58728526(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29b2564e58728526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29b2564e58728526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29B2564E58728526,
        GROUP_NAME,
        "count_rust_t_29b2564e58728526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29b2564e58728526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29b2564e58728526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29b2564e58728526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29b2564e58728526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29b2564e58728526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29b2564e58728526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29b2564e58728526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29b2564e58728526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29b2564e58728526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29b2564e58728526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29b2564e58728526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29b2564e58728526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29b2564e58728526)]
    fn reference_29b2564e58728526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29b2564e58728526"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2a9491a125b6128(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2A9491A125B6128,
        GROUP_NAME,
        "count_rust_pattern_c2a9491a125b6128"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2a9491a125b6128)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2a9491a125b6128)]
    fn rust_c2a9491a125b6128(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2a9491a125b6128"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2a9491a125b6128(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2A9491A125B6128,
        GROUP_NAME,
        "count_rust_pattern_c2a9491a125b6128"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2a9491a125b6128)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2a9491a125b6128)]
    fn reference_c2a9491a125b6128(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2a9491a125b6128"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2ceb11a127b2e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2CEB11A127B2E1D,
        GROUP_NAME,
        "count_rust_pattern_c2ceb11a127b2e1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2ceb11a127b2e1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2ceb11a127b2e1d)]
    fn rust_c2ceb11a127b2e1d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2ceb11a127b2e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2ceb11a127b2e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2CEB11A127B2E1D,
        GROUP_NAME,
        "count_rust_pattern_c2ceb11a127b2e1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2ceb11a127b2e1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2ceb11a127b2e1d)]
    fn reference_c2ceb11a127b2e1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2ceb11a127b2e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2dfa91a128993b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C2DFA91A128993B8, GROUP_NAME, "count_rust_0_c2dfa91a128993b8")]
    #[bench::empty(args = (0usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2dfa91a128993b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2dfa91a128993b8)]
    fn rust_c2dfa91a128993b8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2dfa91a128993b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2dfa91a128993b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2DFA91A128993B8,
        GROUP_NAME,
        "count_rust_0_c2dfa91a128993b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2dfa91a128993b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2dfa91a128993b8)]
    fn reference_c2dfa91a128993b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2dfa91a128993b8"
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
                criterion::BenchmarkId::new(RUST_0FE00413318952BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fe00413318952bc(regime);
                    bencher.iter(|| rust_0fe00413318952bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FE00413318952BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fe00413318952bc(regime);
                    bencher.iter(|| reference_0fe00413318952bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A761D3E993BBC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a761d3e993bbc49(regime);
                    bencher.iter(|| rust_2a761d3e993bbc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A761D3E993BBC49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a761d3e993bbc49(regime);
                    bencher.iter(|| reference_2a761d3e993bbc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FC9AE114070FFEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fc9ae114070ffec(regime);
                    bencher.iter(|| rust_2fc9ae114070ffec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FC9AE114070FFEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fc9ae114070ffec(regime);
                    bencher.iter(|| reference_2fc9ae114070ffec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3193306567EAEE06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3193306567eaee06(regime);
                    bencher.iter(|| rust_3193306567eaee06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3193306567EAEE06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3193306567eaee06(regime);
                    bencher.iter(|| reference_3193306567eaee06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38A7D83F358B2C58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38a7d83f358b2c58(regime);
                    bencher.iter(|| rust_38a7d83f358b2c58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38A7D83F358B2C58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38a7d83f358b2c58(regime);
                    bencher.iter(|| reference_38a7d83f358b2c58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CC975CAE2B24E61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cc975cae2b24e61(regime);
                    bencher.iter(|| rust_3cc975cae2b24e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CC975CAE2B24E61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cc975cae2b24e61(regime);
                    bencher.iter(|| reference_3cc975cae2b24e61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DB201FA55E93A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3db201fa55e93a29(regime);
                    bencher.iter(|| rust_3db201fa55e93a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB201FA55E93A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db201fa55e93a29(regime);
                    bencher.iter(|| reference_3db201fa55e93a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F66FFF260EA6AD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f66fff260ea6ad6(regime);
                    bencher.iter(|| rust_3f66fff260ea6ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F66FFF260EA6AD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f66fff260ea6ad6(regime);
                    bencher.iter(|| reference_3f66fff260ea6ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E3CA9353B4B0AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e3ca9353b4b0ae1(regime);
                    bencher.iter(|| rust_5e3ca9353b4b0ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E3CA9353B4B0AE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e3ca9353b4b0ae1(regime);
                    bencher.iter(|| reference_5e3ca9353b4b0ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69CD81A2C3C5901D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69cd81a2c3c5901d(regime);
                    bencher.iter(|| rust_69cd81a2c3c5901d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69CD81A2C3C5901D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69cd81a2c3c5901d(regime);
                    bencher.iter(|| reference_69cd81a2c3c5901d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D51E1CAA2755490.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d51e1caa2755490(regime);
                    bencher.iter(|| rust_6d51e1caa2755490(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D51E1CAA2755490.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d51e1caa2755490(regime);
                    bencher.iter(|| reference_6d51e1caa2755490(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FFD4F82D5D2183C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ffd4f82d5d2183c(regime);
                    bencher.iter(|| rust_6ffd4f82d5d2183c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FFD4F82D5D2183C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ffd4f82d5d2183c(regime);
                    bencher.iter(|| reference_6ffd4f82d5d2183c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D4FE7326573AF2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d4fe7326573af2b(regime);
                    bencher.iter(|| rust_7d4fe7326573af2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D4FE7326573AF2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d4fe7326573af2b(regime);
                    bencher.iter(|| reference_7d4fe7326573af2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B012E22B94B6058.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b012e22b94b6058(regime);
                    bencher.iter(|| rust_8b012e22b94b6058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B012E22B94B6058.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b012e22b94b6058(regime);
                    bencher.iter(|| reference_8b012e22b94b6058(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D131D1D76AC59BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d131d1d76ac59be(regime);
                    bencher.iter(|| rust_9d131d1d76ac59be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D131D1D76AC59BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d131d1d76ac59be(regime);
                    bencher.iter(|| reference_9d131d1d76ac59be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C182F89FDB221836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c182f89fdb221836(regime);
                    bencher.iter(|| rust_c182f89fdb221836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C182F89FDB221836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c182f89fdb221836(regime);
                    bencher.iter(|| reference_c182f89fdb221836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD40EB33B3966943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd40eb33b3966943(regime);
                    bencher.iter(|| rust_cd40eb33b3966943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD40EB33B3966943.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd40eb33b3966943(regime);
                    bencher.iter(|| reference_cd40eb33b3966943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF888F739484E0EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf888f739484e0eb(regime);
                    bencher.iter(|| rust_cf888f739484e0eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF888F739484E0EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf888f739484e0eb(regime);
                    bencher.iter(|| reference_cf888f739484e0eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1420C579AE4BA7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1420c579ae4ba7b(regime);
                    bencher.iter(|| rust_d1420c579ae4ba7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1420C579AE4BA7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1420c579ae4ba7b(regime);
                    bencher.iter(|| reference_d1420c579ae4ba7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7F5C23FF16ED44E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7f5c23ff16ed44e(regime);
                    bencher.iter(|| rust_e7f5c23ff16ed44e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7F5C23FF16ED44E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7f5c23ff16ed44e(regime);
                    bencher.iter(|| reference_e7f5c23ff16ed44e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A9914B4C1310881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a9914b4c1310881(regime);
                    bencher.iter(|| rust_3a9914b4c1310881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A9914B4C1310881.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a9914b4c1310881(regime);
                    bencher.iter(|| reference_3a9914b4c1310881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F5DCEA7B3ED1102.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f5dcea7b3ed1102(regime);
                    bencher.iter(|| rust_7f5dcea7b3ed1102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F5DCEA7B3ED1102.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f5dcea7b3ed1102(regime);
                    bencher.iter(|| reference_7f5dcea7b3ed1102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C182F19FDB220C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c182f19fdb220c51(regime);
                    bencher.iter(|| rust_c182f19fdb220c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C182F19FDB220C51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c182f19fdb220c51(regime);
                    bencher.iter(|| reference_c182f19fdb220c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C182F29FDB220E04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c182f29fdb220e04(regime);
                    bencher.iter(|| rust_c182f29fdb220e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C182F29FDB220E04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c182f29fdb220e04(regime);
                    bencher.iter(|| reference_c182f29fdb220e04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17785D29806BDA11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17785d29806bda11(regime);
                    bencher.iter(|| rust_17785d29806bda11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17785D29806BDA11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17785d29806bda11(regime);
                    bencher.iter(|| reference_17785d29806bda11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28B3764E5799FB89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28b3764e5799fb89(regime);
                    bencher.iter(|| rust_28b3764e5799fb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28B3764E5799FB89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28b3764e5799fb89(regime);
                    bencher.iter(|| reference_28b3764e5799fb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28C7A684D0104EEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28c7a684d0104eee(regime);
                    bencher.iter(|| rust_28c7a684d0104eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28C7A684D0104EEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28c7a684d0104eee(regime);
                    bencher.iter(|| reference_28c7a684d0104eee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2990564E58559EC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2990564e58559ec0(regime);
                    bencher.iter(|| rust_2990564e58559ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2990564E58559EC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2990564e58559ec0(regime);
                    bencher.iter(|| reference_2990564e58559ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29B2564E58728526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29b2564e58728526(regime);
                    bencher.iter(|| rust_29b2564e58728526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29B2564E58728526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29b2564e58728526(regime);
                    bencher.iter(|| reference_29b2564e58728526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2A9491A125B6128.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2a9491a125b6128(regime);
                    bencher.iter(|| rust_c2a9491a125b6128(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2A9491A125B6128.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2a9491a125b6128(regime);
                    bencher.iter(|| reference_c2a9491a125b6128(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2CEB11A127B2E1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2ceb11a127b2e1d(regime);
                    bencher.iter(|| rust_c2ceb11a127b2e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2CEB11A127B2E1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2ceb11a127b2e1d(regime);
                    bencher.iter(|| reference_c2ceb11a127b2e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2DFA91A128993B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2dfa91a128993b8(regime);
                    bencher.iter(|| rust_c2dfa91a128993b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2DFA91A128993B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2dfa91a128993b8(regime);
                    bencher.iter(|| reference_c2dfa91a128993b8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0FE00413318952BC , REFERENCE_0FE00413318952BC , RUST_2A761D3E993BBC49 , REFERENCE_2A761D3E993BBC49 , RUST_2FC9AE114070FFEC , REFERENCE_2FC9AE114070FFEC , RUST_3193306567EAEE06 , REFERENCE_3193306567EAEE06 , RUST_38A7D83F358B2C58 , REFERENCE_38A7D83F358B2C58 , RUST_3CC975CAE2B24E61 , REFERENCE_3CC975CAE2B24E61 , RUST_3DB201FA55E93A29 , REFERENCE_3DB201FA55E93A29 , RUST_3F66FFF260EA6AD6 , REFERENCE_3F66FFF260EA6AD6 , RUST_5E3CA9353B4B0AE1 , REFERENCE_5E3CA9353B4B0AE1 , RUST_69CD81A2C3C5901D , REFERENCE_69CD81A2C3C5901D , RUST_6D51E1CAA2755490 , REFERENCE_6D51E1CAA2755490 , RUST_6FFD4F82D5D2183C , REFERENCE_6FFD4F82D5D2183C , RUST_7D4FE7326573AF2B , REFERENCE_7D4FE7326573AF2B , RUST_8B012E22B94B6058 , REFERENCE_8B012E22B94B6058 , RUST_9D131D1D76AC59BE , REFERENCE_9D131D1D76AC59BE , RUST_C182F89FDB221836 , REFERENCE_C182F89FDB221836 , RUST_CD40EB33B3966943 , REFERENCE_CD40EB33B3966943 , RUST_CF888F739484E0EB , REFERENCE_CF888F739484E0EB , RUST_D1420C579AE4BA7B , REFERENCE_D1420C579AE4BA7B , RUST_E7F5C23FF16ED44E , REFERENCE_E7F5C23FF16ED44E , RUST_3A9914B4C1310881 , REFERENCE_3A9914B4C1310881 , RUST_7F5DCEA7B3ED1102 , REFERENCE_7F5DCEA7B3ED1102 , RUST_C182F19FDB220C51 , REFERENCE_C182F19FDB220C51 , RUST_C182F29FDB220E04 , REFERENCE_C182F29FDB220E04 , RUST_17785D29806BDA11 , REFERENCE_17785D29806BDA11 , RUST_28B3764E5799FB89 , REFERENCE_28B3764E5799FB89 , RUST_28C7A684D0104EEE , REFERENCE_28C7A684D0104EEE , RUST_2990564E58559EC0 , REFERENCE_2990564E58559EC0 , RUST_29B2564E58728526 , REFERENCE_29B2564E58728526 , RUST_C2A9491A125B6128 , REFERENCE_C2A9491A125B6128 , RUST_C2CEB11A127B2E1D , REFERENCE_C2CEB11A127B2E1D , RUST_C2DFA91A128993B8 , REFERENCE_C2DFA91A128993B8] , } , } ,);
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
