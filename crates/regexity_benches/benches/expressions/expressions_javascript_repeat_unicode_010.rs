//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_010";
regexity::regex!(Native0, "\\{(.)?snapshotSuffix\\}", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\{(.)?snapshotSuffix\\}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\{(.)?ext\\}", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\{(.)?ext\\}", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\{(.)?testFileBaseName\\}", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\{(.)?testFileBaseName\\}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\{(.)?arg\\}", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\{(.)?arg\\}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\{(.)?snapshotDir\\}", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\{(.)?snapshotDir\\}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\{(.)?testFilePath\\}", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\{(.)?testFilePath\\}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "url\\(['\"]?([\\w-]+:)\\/\\/",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "url\\(['\"]?([\\w-]+:)\\/\\/", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "#(?:semver:)?(.+)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "#(?:semver:)?(.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "charset=\"?([^;\"\\s]*)\"?", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "charset=\"?([^;\"\\s]*)\"?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\{@link(?:code)?.*?([^} ]+)\\}",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\{@link(?:code)?.*?([^} ]+)\\}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "falls?\\s?through", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "falls?\\s?through", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "filter\\(,?hasnot2=([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "filter\\(,?hasnot2=([^)]+)\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "filter\\(,?hasnottext=([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "filter\\(,?hasnottext=([^)]+)\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "filter\\(,?hastext=([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "filter\\(,?hastext=([^)]+)\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "filter\\(,?has2=([^)]+)\\)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "filter\\(,?has2=([^)]+)\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\/\\/ #region html entities\\r?\\n[\\s\\S]+?\\/\\/ #endregion\\r?\\n",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\/\\/ #region html entities\\r?\\n[\\s\\S]+?\\/\\/ #endregion\\r?\\n",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "re.compile\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "re.compile\\(([^)]+)\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "pattern.compile\\(([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "pattern.compile\\(([^)]+)\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[^\"'\\\\\\n\\r\\f]+", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[^\"'\\\\\\n\\r\\f]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[\\f\\v\\u0085\\ufeff\\u00a0\\u1680\\u180e\\u2000\\u2001\\u2002\\u2003\\u2004\\u2005\\u2006\\u2007\\u2008\\u2009\\u200a\\u200b\\u202f\\u205f\\u3000]+",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "[\\f\\v\\u0085\\ufeff\\u00a0\\u1680\\u180e\\u2000\\u2001\\u2002\\u2003\\u2004\\u2005\\u2006\\u2007\\u2008\\u2009\\u200a\\u200b\\u202f\\u205f\\u3000]+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^a-zA-Z0-9]+", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^a-zA-Z0-9]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^ \\t\\n\\r\\u000C]+", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^ \\t\\n\\r\\u000C]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^a-z0-9@_-]+", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^a-z0-9@_-]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^ \\r\\n\\t]+", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^ \\r\\n\\t]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^a-z0-9]+", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^a-z0-9]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^a-z0-9._-]+", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^a-z0-9._-]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[\\w$-]+", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[\\w$-]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[\\s,]+", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[\\s,]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "[^\\u0130\\u0131\\u00DFa-z0-9\\\\/:\\-_\\. ]+",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "[^\\u0130\\u0131\\u00DFa-z0-9\\\\/:\\-_\\. ]+",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[^\\s,]+", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[^\\s,]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[\\d.]+", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[\\d.]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^\\n\\r]+", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^\\n\\r]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8442usize,
        id: "5e9f4099ca45dcd0",
        pattern: "\\{(.)?snapshotSuffix\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8438usize,
        id: "64db2869860690be",
        pattern: "\\{(.)?ext\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8444usize,
        id: "700c2384ba3d6175",
        pattern: "\\{(.)?testFileBaseName\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8437usize,
        id: "7042c53fbcc860bd",
        pattern: "\\{(.)?arg\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8441usize,
        id: "82e78c2e4f0cf96a",
        pattern: "\\{(.)?snapshotDir\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 8447usize,
        id: "a5a24183d89defb8",
        pattern: "\\{(.)?testFilePath\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 13852usize,
        id: "b058faa56dde2b6c",
        pattern: "url\\(['\"]?([\\w-]+:)\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/snapshotRenderer.ts",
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
        index: 316usize,
        id: "13f134fe99bae70d",
        pattern: "#(?:semver:)?(.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 13139usize,
        id: "b21f3522dc0c418b",
        pattern: "charset=\"?([^;\"\\s]*)\"?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/FileLoader.js",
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
        index: 8481usize,
        id: "d7349e9ad6ecdcd1",
        pattern: "\\{@link(?:code)?.*?([^} ]+)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 13268usize,
        id: "e96344f808d5bcbd",
        pattern: "falls?\\s?through",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-fallthrough.js",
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
        index: 13282usize,
        id: "37611f01802e9f4e",
        pattern: "filter\\(,?hasnot2=([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13283usize,
        id: "63cadaa086032625",
        pattern: "filter\\(,?hasnottext=([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13284usize,
        id: "dc509f18b231f6e4",
        pattern: "filter\\(,?hastext=([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13281usize,
        id: "f6dff259b7d255bd",
        pattern: "filter\\(,?has2=([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6868usize,
        id: "dd3e85a6e4947228",
        pattern: "\\/\\/ #region html entities\\r?\\n[\\s\\S]+?\\/\\/ #endregion\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-entities.js",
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
        index: 13685usize,
        id: "436d406faa08d5e1",
        pattern: "re.compile\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13632usize,
        id: "9513ac92fff4e4d6",
        pattern: "pattern.compile\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 5858usize,
        id: "150f823d075e06bd",
        pattern: "[^\"'\\\\\\n\\r\\f]+",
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
        index: 5679usize,
        id: "1cee760955e8eb12",
        pattern: "[\\f\\v\\u0085\\ufeff\\u00a0\\u1680\\u180e\\u2000\\u2001\\u2002\\u2003\\u2004\\u2005\\u2006\\u2007\\u2008\\u2009\\u200a\\u200b\\u202f\\u205f\\u3000]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-irregular-whitespace.js",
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
        index: 6095usize,
        id: "23e86ab22fe6f73e",
        pattern: "[^a-zA-Z0-9]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/retire-path.js",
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
        index: 5853usize,
        id: "2ccdd74a8d3c1e66",
        pattern: "[^ \\t\\n\\r\\u000C]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 6061usize,
        id: "32cb1c9c0dbb5f36",
        pattern: "[^a-z0-9@_-]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssIcssExportDependency.js",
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
        index: 5852usize,
        id: "4086934ee157f65c",
        pattern: "[^ \\r\\n\\t]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-shell/sources/index.ts",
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
        index: 6068usize,
        id: "5c4615d882bf890e",
        pattern: "[^a-z0-9]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/annotateView.tsx",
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
        index: 6058usize,
        id: "5e702807c1a2d52c",
        pattern: "[^a-z0-9._-]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/benchmarking/compare/profile-diff.mjs",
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
        index: 5788usize,
        id: "5ee137a82cd711d0",
        pattern: "[\\w$-]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/extract_svelte_ignore.js",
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
        index: 5729usize,
        id: "6c3d2f4dfd3b3f81",
        pattern: "[\\s,]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 6011usize,
        id: "7419aa9f97e2c8a7",
        pattern: "[^\\u0130\\u0131\\u00DFa-z0-9\\\\/:\\-_\\. ]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/utils.ts",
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
        index: 6002usize,
        id: "760ae243512ec767",
        pattern: "[^\\s,]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 5675usize,
        id: "7ab76bfd06078d90",
        pattern: "[\\d.]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/compare-breakpoints.ts",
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
        index: 5987usize,
        id: "7c0c4338a8ee3b24",
        pattern: "[^\\n\\r]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/format-diff.js",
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
    fn setup_native_5e9f4099ca45dcd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E9F4099CA45DCD0,
        GROUP_NAME,
        "count_javascript_snapshotsuffix_5e9f4099ca45dcd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e9f4099ca45dcd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e9f4099ca45dcd0)]
    fn native_5e9f4099ca45dcd0(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e9f4099ca45dcd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e9f4099ca45dcd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E9F4099CA45DCD0,
        GROUP_NAME,
        "count_rust_snapshotsuffix_5e9f4099ca45dcd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e9f4099ca45dcd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e9f4099ca45dcd0)]
    fn rust_5e9f4099ca45dcd0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e9f4099ca45dcd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e9f4099ca45dcd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E9F4099CA45DCD0,
        GROUP_NAME,
        "count_rust_snapshotsuffix_5e9f4099ca45dcd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e9f4099ca45dcd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e9f4099ca45dcd0)]
    fn reference_5e9f4099ca45dcd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e9f4099ca45dcd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64db2869860690be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64DB2869860690BE,
        GROUP_NAME,
        "count_javascript_ext_64db2869860690be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64db2869860690be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64db2869860690be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64db2869860690be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64db2869860690be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64db2869860690be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64db2869860690be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64db2869860690be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64db2869860690be)]
    #[bench::space_run(args = (8usize), setup = setup_native_64db2869860690be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64db2869860690be)]
    #[bench::alternating(args = (10usize), setup = setup_native_64db2869860690be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64db2869860690be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64db2869860690be)]
    fn native_64db2869860690be(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64db2869860690be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64db2869860690be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_64DB2869860690BE, GROUP_NAME, "count_rust_ext_64db2869860690be")]
    #[bench::empty(args = (0usize), setup = setup_rust_64db2869860690be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64db2869860690be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64db2869860690be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64db2869860690be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64db2869860690be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64db2869860690be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64db2869860690be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64db2869860690be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64db2869860690be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64db2869860690be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64db2869860690be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64db2869860690be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64db2869860690be)]
    fn rust_64db2869860690be(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64db2869860690be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64db2869860690be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64DB2869860690BE,
        GROUP_NAME,
        "count_rust_ext_64db2869860690be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64db2869860690be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64db2869860690be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64db2869860690be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64db2869860690be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64db2869860690be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64db2869860690be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64db2869860690be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64db2869860690be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64db2869860690be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64db2869860690be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64db2869860690be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64db2869860690be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64db2869860690be)]
    fn reference_64db2869860690be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64db2869860690be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_700c2384ba3d6175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_700C2384BA3D6175,
        GROUP_NAME,
        "count_javascript_testfilebasename_700c2384ba3d6175"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::zero_run(args = (7usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::space_run(args = (8usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::newline_run(args = (9usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::alternating(args = (10usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_700c2384ba3d6175)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_700c2384ba3d6175)]
    fn native_700c2384ba3d6175(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_700c2384ba3d6175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_700c2384ba3d6175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_700C2384BA3D6175,
        GROUP_NAME,
        "count_rust_testfilebasename_700c2384ba3d6175"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_700c2384ba3d6175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_700c2384ba3d6175)]
    fn rust_700c2384ba3d6175(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_700c2384ba3d6175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_700c2384ba3d6175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_700C2384BA3D6175,
        GROUP_NAME,
        "count_rust_testfilebasename_700c2384ba3d6175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_700c2384ba3d6175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_700c2384ba3d6175)]
    fn reference_700c2384ba3d6175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_700c2384ba3d6175"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7042c53fbcc860bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7042C53FBCC860BD,
        GROUP_NAME,
        "count_javascript_arg_7042c53fbcc860bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7042c53fbcc860bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7042c53fbcc860bd)]
    fn native_7042c53fbcc860bd(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7042c53fbcc860bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7042c53fbcc860bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7042C53FBCC860BD, GROUP_NAME, "count_rust_arg_7042c53fbcc860bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7042c53fbcc860bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7042c53fbcc860bd)]
    fn rust_7042c53fbcc860bd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7042c53fbcc860bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7042c53fbcc860bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7042C53FBCC860BD,
        GROUP_NAME,
        "count_rust_arg_7042c53fbcc860bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7042c53fbcc860bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7042c53fbcc860bd)]
    fn reference_7042c53fbcc860bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7042c53fbcc860bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82e78c2e4f0cf96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82E78C2E4F0CF96A,
        GROUP_NAME,
        "count_javascript_snapshotdir_82e78c2e4f0cf96a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::space_run(args = (8usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::alternating(args = (10usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82e78c2e4f0cf96a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82e78c2e4f0cf96a)]
    fn native_82e78c2e4f0cf96a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82e78c2e4f0cf96a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82e78c2e4f0cf96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82E78C2E4F0CF96A,
        GROUP_NAME,
        "count_rust_snapshotdir_82e78c2e4f0cf96a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82e78c2e4f0cf96a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82e78c2e4f0cf96a)]
    fn rust_82e78c2e4f0cf96a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82e78c2e4f0cf96a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82e78c2e4f0cf96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82E78C2E4F0CF96A,
        GROUP_NAME,
        "count_rust_snapshotdir_82e78c2e4f0cf96a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82e78c2e4f0cf96a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82e78c2e4f0cf96a)]
    fn reference_82e78c2e4f0cf96a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82e78c2e4f0cf96a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5a24183d89defb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5A24183D89DEFB8,
        GROUP_NAME,
        "count_javascript_testfilepath_a5a24183d89defb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5a24183d89defb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5a24183d89defb8)]
    fn native_a5a24183d89defb8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5a24183d89defb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5a24183d89defb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5A24183D89DEFB8,
        GROUP_NAME,
        "count_rust_testfilepath_a5a24183d89defb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5a24183d89defb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5a24183d89defb8)]
    fn rust_a5a24183d89defb8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5a24183d89defb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5a24183d89defb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5A24183D89DEFB8,
        GROUP_NAME,
        "count_rust_testfilepath_a5a24183d89defb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5a24183d89defb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5a24183d89defb8)]
    fn reference_a5a24183d89defb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5a24183d89defb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b058faa56dde2b6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B058FAA56DDE2B6C,
        GROUP_NAME,
        "count_javascript_url_w_b058faa56dde2b6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b058faa56dde2b6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b058faa56dde2b6c)]
    fn native_b058faa56dde2b6c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b058faa56dde2b6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b058faa56dde2b6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B058FAA56DDE2B6C, GROUP_NAME, "count_rust_url_w_b058faa56dde2b6c")]
    #[bench::empty(args = (0usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b058faa56dde2b6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b058faa56dde2b6c)]
    fn rust_b058faa56dde2b6c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b058faa56dde2b6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b058faa56dde2b6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B058FAA56DDE2B6C,
        GROUP_NAME,
        "count_rust_url_w_b058faa56dde2b6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b058faa56dde2b6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b058faa56dde2b6c)]
    fn reference_b058faa56dde2b6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b058faa56dde2b6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13f134fe99bae70d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13F134FE99BAE70D,
        GROUP_NAME,
        "count_javascript_semver_13f134fe99bae70d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::space_run(args = (8usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::alternating(args = (10usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13f134fe99bae70d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13f134fe99bae70d)]
    fn native_13f134fe99bae70d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13f134fe99bae70d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13f134fe99bae70d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13F134FE99BAE70D,
        GROUP_NAME,
        "count_rust_semver_13f134fe99bae70d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13f134fe99bae70d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13f134fe99bae70d)]
    fn rust_13f134fe99bae70d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13f134fe99bae70d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13f134fe99bae70d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13F134FE99BAE70D,
        GROUP_NAME,
        "count_rust_semver_13f134fe99bae70d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13f134fe99bae70d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13f134fe99bae70d)]
    fn reference_13f134fe99bae70d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13f134fe99bae70d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b21f3522dc0c418b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B21F3522DC0C418B,
        GROUP_NAME,
        "count_javascript_charset_s_b21f3522dc0c418b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b21f3522dc0c418b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b21f3522dc0c418b)]
    fn native_b21f3522dc0c418b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b21f3522dc0c418b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b21f3522dc0c418b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B21F3522DC0C418B,
        GROUP_NAME,
        "count_rust_charset_s_b21f3522dc0c418b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b21f3522dc0c418b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b21f3522dc0c418b)]
    fn rust_b21f3522dc0c418b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b21f3522dc0c418b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b21f3522dc0c418b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B21F3522DC0C418B,
        GROUP_NAME,
        "count_rust_charset_s_b21f3522dc0c418b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b21f3522dc0c418b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b21f3522dc0c418b)]
    fn reference_b21f3522dc0c418b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b21f3522dc0c418b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7349e9ad6ecdcd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7349E9AD6ECDCD1,
        GROUP_NAME,
        "count_javascript_link_code_d7349e9ad6ecdcd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7349e9ad6ecdcd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7349e9ad6ecdcd1)]
    fn native_d7349e9ad6ecdcd1(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7349e9ad6ecdcd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7349e9ad6ecdcd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7349E9AD6ECDCD1,
        GROUP_NAME,
        "count_rust_link_code_d7349e9ad6ecdcd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7349e9ad6ecdcd1)]
    fn rust_d7349e9ad6ecdcd1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7349e9ad6ecdcd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7349e9ad6ecdcd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7349E9AD6ECDCD1,
        GROUP_NAME,
        "count_rust_link_code_d7349e9ad6ecdcd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7349e9ad6ecdcd1)]
    fn reference_d7349e9ad6ecdcd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7349e9ad6ecdcd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e96344f808d5bcbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E96344F808D5BCBD,
        GROUP_NAME,
        "count_javascript_falls_s_through_e96344f808d5bcbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e96344f808d5bcbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e96344f808d5bcbd)]
    fn native_e96344f808d5bcbd(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e96344f808d5bcbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e96344f808d5bcbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E96344F808D5BCBD,
        GROUP_NAME,
        "count_rust_falls_s_through_e96344f808d5bcbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e96344f808d5bcbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e96344f808d5bcbd)]
    fn rust_e96344f808d5bcbd(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e96344f808d5bcbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e96344f808d5bcbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E96344F808D5BCBD,
        GROUP_NAME,
        "count_rust_falls_s_through_e96344f808d5bcbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e96344f808d5bcbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e96344f808d5bcbd)]
    fn reference_e96344f808d5bcbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e96344f808d5bcbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37611f01802e9f4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37611F01802E9F4E,
        GROUP_NAME,
        "count_rust_filter_hasnot2_37611f01802e9f4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37611f01802e9f4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37611f01802e9f4e)]
    fn rust_37611f01802e9f4e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37611f01802e9f4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37611f01802e9f4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37611F01802E9F4E,
        GROUP_NAME,
        "count_rust_filter_hasnot2_37611f01802e9f4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37611f01802e9f4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37611f01802e9f4e)]
    fn reference_37611f01802e9f4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37611f01802e9f4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63cadaa086032625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63CADAA086032625,
        GROUP_NAME,
        "count_rust_filter_hasnottext_63cadaa086032625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63cadaa086032625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63cadaa086032625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63cadaa086032625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63cadaa086032625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63cadaa086032625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63cadaa086032625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63cadaa086032625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63cadaa086032625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63cadaa086032625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63cadaa086032625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63cadaa086032625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63cadaa086032625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63cadaa086032625)]
    fn rust_63cadaa086032625(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63cadaa086032625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63cadaa086032625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63CADAA086032625,
        GROUP_NAME,
        "count_rust_filter_hasnottext_63cadaa086032625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63cadaa086032625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63cadaa086032625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63cadaa086032625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63cadaa086032625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63cadaa086032625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63cadaa086032625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63cadaa086032625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63cadaa086032625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63cadaa086032625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63cadaa086032625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63cadaa086032625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63cadaa086032625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63cadaa086032625)]
    fn reference_63cadaa086032625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63cadaa086032625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc509f18b231f6e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC509F18B231F6E4,
        GROUP_NAME,
        "count_rust_filter_hastext_dc509f18b231f6e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc509f18b231f6e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc509f18b231f6e4)]
    fn rust_dc509f18b231f6e4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc509f18b231f6e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc509f18b231f6e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC509F18B231F6E4,
        GROUP_NAME,
        "count_rust_filter_hastext_dc509f18b231f6e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc509f18b231f6e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc509f18b231f6e4)]
    fn reference_dc509f18b231f6e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc509f18b231f6e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6dff259b7d255bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6DFF259B7D255BD,
        GROUP_NAME,
        "count_rust_filter_has2_f6dff259b7d255bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6dff259b7d255bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6dff259b7d255bd)]
    fn rust_f6dff259b7d255bd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6dff259b7d255bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6dff259b7d255bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6DFF259B7D255BD,
        GROUP_NAME,
        "count_rust_filter_has2_f6dff259b7d255bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6dff259b7d255bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6dff259b7d255bd)]
    fn reference_f6dff259b7d255bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6dff259b7d255bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd3e85a6e4947228(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD3E85A6E4947228,
        GROUP_NAME,
        "count_rust_region_html_entities_r_dd3e85a6e4947228"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd3e85a6e4947228)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd3e85a6e4947228)]
    fn rust_dd3e85a6e4947228(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd3e85a6e4947228"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd3e85a6e4947228(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD3E85A6E4947228,
        GROUP_NAME,
        "count_rust_region_html_entities_r_dd3e85a6e4947228"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd3e85a6e4947228)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd3e85a6e4947228)]
    fn reference_dd3e85a6e4947228(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd3e85a6e4947228"
        );
        std::hint::black_box(result)
    }
    fn setup_native_436d406faa08d5e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_436D406FAA08D5E1,
        GROUP_NAME,
        "count_javascript_re_compile_436d406faa08d5e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_436d406faa08d5e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_436d406faa08d5e1)]
    fn native_436d406faa08d5e1(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_436d406faa08d5e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_436d406faa08d5e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_436D406FAA08D5E1,
        GROUP_NAME,
        "count_rust_re_compile_436d406faa08d5e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_436d406faa08d5e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_436d406faa08d5e1)]
    fn rust_436d406faa08d5e1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_436d406faa08d5e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_436d406faa08d5e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_436D406FAA08D5E1,
        GROUP_NAME,
        "count_rust_re_compile_436d406faa08d5e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_436d406faa08d5e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_436d406faa08d5e1)]
    fn reference_436d406faa08d5e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_436d406faa08d5e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9513ac92fff4e4d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9513AC92FFF4E4D6,
        GROUP_NAME,
        "count_javascript_pattern_compile_9513ac92fff4e4d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9513ac92fff4e4d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9513ac92fff4e4d6)]
    fn native_9513ac92fff4e4d6(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9513ac92fff4e4d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9513ac92fff4e4d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9513AC92FFF4E4D6,
        GROUP_NAME,
        "count_rust_pattern_compile_9513ac92fff4e4d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9513ac92fff4e4d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9513ac92fff4e4d6)]
    fn rust_9513ac92fff4e4d6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9513ac92fff4e4d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9513ac92fff4e4d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9513AC92FFF4E4D6,
        GROUP_NAME,
        "count_rust_pattern_compile_9513ac92fff4e4d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9513ac92fff4e4d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9513ac92fff4e4d6)]
    fn reference_9513ac92fff4e4d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9513ac92fff4e4d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_150f823d075e06bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_150F823D075E06BD, GROUP_NAME, "count_rust_n_r_f_150f823d075e06bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_150f823d075e06bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_150f823d075e06bd)]
    fn rust_150f823d075e06bd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_150f823d075e06bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_150f823d075e06bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_150F823D075E06BD,
        GROUP_NAME,
        "count_rust_n_r_f_150f823d075e06bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_150f823d075e06bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_150f823d075e06bd)]
    fn reference_150f823d075e06bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_150f823d075e06bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cee760955e8eb12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CEE760955E8EB12,
        GROUP_NAME,
        "count_rust_f_v_u0085_ufeff_1cee760955e8eb12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cee760955e8eb12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cee760955e8eb12)]
    fn rust_1cee760955e8eb12(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cee760955e8eb12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cee760955e8eb12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CEE760955E8EB12,
        GROUP_NAME,
        "count_rust_f_v_u0085_ufeff_1cee760955e8eb12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cee760955e8eb12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cee760955e8eb12)]
    fn reference_1cee760955e8eb12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cee760955e8eb12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23e86ab22fe6f73e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23E86AB22FE6F73E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_23e86ab22fe6f73e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23e86ab22fe6f73e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23e86ab22fe6f73e)]
    fn rust_23e86ab22fe6f73e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23e86ab22fe6f73e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23e86ab22fe6f73e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23E86AB22FE6F73E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_23e86ab22fe6f73e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23e86ab22fe6f73e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23e86ab22fe6f73e)]
    fn reference_23e86ab22fe6f73e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23e86ab22fe6f73e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ccdd74a8d3c1e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CCDD74A8D3C1E66,
        GROUP_NAME,
        "count_rust_t_n_r_u000c_2ccdd74a8d3c1e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ccdd74a8d3c1e66)]
    fn rust_2ccdd74a8d3c1e66(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ccdd74a8d3c1e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ccdd74a8d3c1e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CCDD74A8D3C1E66,
        GROUP_NAME,
        "count_rust_t_n_r_u000c_2ccdd74a8d3c1e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ccdd74a8d3c1e66)]
    fn reference_2ccdd74a8d3c1e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ccdd74a8d3c1e66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32cb1c9c0dbb5f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32CB1C9C0DBB5F36,
        GROUP_NAME,
        "count_rust_a_z0_9_32cb1c9c0dbb5f36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32cb1c9c0dbb5f36)]
    fn rust_32cb1c9c0dbb5f36(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32cb1c9c0dbb5f36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32cb1c9c0dbb5f36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32CB1C9C0DBB5F36,
        GROUP_NAME,
        "count_rust_a_z0_9_32cb1c9c0dbb5f36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32cb1c9c0dbb5f36)]
    fn reference_32cb1c9c0dbb5f36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32cb1c9c0dbb5f36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4086934ee157f65c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4086934EE157F65C, GROUP_NAME, "count_rust_r_n_t_4086934ee157f65c")]
    #[bench::empty(args = (0usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4086934ee157f65c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4086934ee157f65c)]
    fn rust_4086934ee157f65c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4086934ee157f65c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4086934ee157f65c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4086934EE157F65C,
        GROUP_NAME,
        "count_rust_r_n_t_4086934ee157f65c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4086934ee157f65c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4086934ee157f65c)]
    fn reference_4086934ee157f65c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4086934ee157f65c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c4615d882bf890e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C4615D882BF890E,
        GROUP_NAME,
        "count_rust_a_z0_9_5c4615d882bf890e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c4615d882bf890e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c4615d882bf890e)]
    fn rust_5c4615d882bf890e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c4615d882bf890e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c4615d882bf890e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C4615D882BF890E,
        GROUP_NAME,
        "count_rust_a_z0_9_5c4615d882bf890e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c4615d882bf890e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c4615d882bf890e)]
    fn reference_5c4615d882bf890e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c4615d882bf890e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e702807c1a2d52c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E702807C1A2D52C,
        GROUP_NAME,
        "count_rust_a_z0_9_5e702807c1a2d52c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e702807c1a2d52c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e702807c1a2d52c)]
    fn rust_5e702807c1a2d52c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e702807c1a2d52c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e702807c1a2d52c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E702807C1A2D52C,
        GROUP_NAME,
        "count_rust_a_z0_9_5e702807c1a2d52c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e702807c1a2d52c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e702807c1a2d52c)]
    fn reference_5e702807c1a2d52c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e702807c1a2d52c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ee137a82cd711d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EE137A82CD711D0,
        GROUP_NAME,
        "count_javascript_w_5ee137a82cd711d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ee137a82cd711d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ee137a82cd711d0)]
    fn native_5ee137a82cd711d0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ee137a82cd711d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ee137a82cd711d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5EE137A82CD711D0, GROUP_NAME, "count_rust_w_5ee137a82cd711d0")]
    #[bench::empty(args = (0usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ee137a82cd711d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ee137a82cd711d0)]
    fn rust_5ee137a82cd711d0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ee137a82cd711d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ee137a82cd711d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EE137A82CD711D0,
        GROUP_NAME,
        "count_rust_w_5ee137a82cd711d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ee137a82cd711d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ee137a82cd711d0)]
    fn reference_5ee137a82cd711d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ee137a82cd711d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c3d2f4dfd3b3f81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C3D2F4DFD3B3F81,
        GROUP_NAME,
        "count_javascript_s_6c3d2f4dfd3b3f81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c3d2f4dfd3b3f81)]
    fn native_6c3d2f4dfd3b3f81(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c3d2f4dfd3b3f81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c3d2f4dfd3b3f81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C3D2F4DFD3B3F81, GROUP_NAME, "count_rust_s_6c3d2f4dfd3b3f81")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c3d2f4dfd3b3f81)]
    fn rust_6c3d2f4dfd3b3f81(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c3d2f4dfd3b3f81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c3d2f4dfd3b3f81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C3D2F4DFD3B3F81,
        GROUP_NAME,
        "count_rust_s_6c3d2f4dfd3b3f81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c3d2f4dfd3b3f81)]
    fn reference_6c3d2f4dfd3b3f81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c3d2f4dfd3b3f81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7419aa9f97e2c8a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7419AA9F97E2C8A7,
        GROUP_NAME,
        "count_rust_u0130_u0131_u00dfa_z0_7419aa9f97e2c8a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7419aa9f97e2c8a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7419aa9f97e2c8a7)]
    fn rust_7419aa9f97e2c8a7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7419aa9f97e2c8a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7419aa9f97e2c8a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7419AA9F97E2C8A7,
        GROUP_NAME,
        "count_rust_u0130_u0131_u00dfa_z0_7419aa9f97e2c8a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7419aa9f97e2c8a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7419aa9f97e2c8a7)]
    fn reference_7419aa9f97e2c8a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7419aa9f97e2c8a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_760ae243512ec767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_760AE243512EC767,
        GROUP_NAME,
        "count_javascript_s_760ae243512ec767"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_760ae243512ec767)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_760ae243512ec767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_760ae243512ec767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_760ae243512ec767)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_760ae243512ec767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_760ae243512ec767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_760ae243512ec767)]
    #[bench::zero_run(args = (7usize), setup = setup_native_760ae243512ec767)]
    #[bench::space_run(args = (8usize), setup = setup_native_760ae243512ec767)]
    #[bench::newline_run(args = (9usize), setup = setup_native_760ae243512ec767)]
    #[bench::alternating(args = (10usize), setup = setup_native_760ae243512ec767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_760ae243512ec767)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_760ae243512ec767)]
    fn native_760ae243512ec767(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_760ae243512ec767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_760ae243512ec767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_760AE243512EC767, GROUP_NAME, "count_rust_s_760ae243512ec767")]
    #[bench::empty(args = (0usize), setup = setup_rust_760ae243512ec767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_760ae243512ec767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_760ae243512ec767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_760ae243512ec767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_760ae243512ec767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_760ae243512ec767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_760ae243512ec767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_760ae243512ec767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_760ae243512ec767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_760ae243512ec767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_760ae243512ec767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_760ae243512ec767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_760ae243512ec767)]
    fn rust_760ae243512ec767(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_760ae243512ec767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_760ae243512ec767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_760AE243512EC767,
        GROUP_NAME,
        "count_rust_s_760ae243512ec767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_760ae243512ec767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_760ae243512ec767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_760ae243512ec767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_760ae243512ec767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_760ae243512ec767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_760ae243512ec767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_760ae243512ec767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_760ae243512ec767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_760ae243512ec767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_760ae243512ec767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_760ae243512ec767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_760ae243512ec767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_760ae243512ec767)]
    fn reference_760ae243512ec767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_760ae243512ec767"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ab76bfd06078d90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7AB76BFD06078D90,
        GROUP_NAME,
        "count_javascript_d_7ab76bfd06078d90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ab76bfd06078d90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ab76bfd06078d90)]
    fn native_7ab76bfd06078d90(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ab76bfd06078d90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ab76bfd06078d90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7AB76BFD06078D90, GROUP_NAME, "count_rust_d_7ab76bfd06078d90")]
    #[bench::empty(args = (0usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ab76bfd06078d90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ab76bfd06078d90)]
    fn rust_7ab76bfd06078d90(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ab76bfd06078d90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ab76bfd06078d90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AB76BFD06078D90,
        GROUP_NAME,
        "count_rust_d_7ab76bfd06078d90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ab76bfd06078d90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ab76bfd06078d90)]
    fn reference_7ab76bfd06078d90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ab76bfd06078d90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c0c4338a8ee3b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7C0C4338A8EE3B24, GROUP_NAME, "count_rust_n_r_7c0c4338a8ee3b24")]
    #[bench::empty(args = (0usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c0c4338a8ee3b24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c0c4338a8ee3b24)]
    fn rust_7c0c4338a8ee3b24(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c0c4338a8ee3b24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c0c4338a8ee3b24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C0C4338A8EE3B24,
        GROUP_NAME,
        "count_rust_n_r_7c0c4338a8ee3b24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c0c4338a8ee3b24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c0c4338a8ee3b24)]
    fn reference_7c0c4338a8ee3b24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c0c4338a8ee3b24"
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
                criterion::BenchmarkId::new(NATIVE_5E9F4099CA45DCD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e9f4099ca45dcd0(regime);
                    bencher.iter(|| native_5e9f4099ca45dcd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E9F4099CA45DCD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e9f4099ca45dcd0(regime);
                    bencher.iter(|| rust_5e9f4099ca45dcd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E9F4099CA45DCD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e9f4099ca45dcd0(regime);
                    bencher.iter(|| reference_5e9f4099ca45dcd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64DB2869860690BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64db2869860690be(regime);
                    bencher.iter(|| native_64db2869860690be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64DB2869860690BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64db2869860690be(regime);
                    bencher.iter(|| rust_64db2869860690be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64DB2869860690BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64db2869860690be(regime);
                    bencher.iter(|| reference_64db2869860690be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_700C2384BA3D6175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_700c2384ba3d6175(regime);
                    bencher.iter(|| native_700c2384ba3d6175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_700C2384BA3D6175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_700c2384ba3d6175(regime);
                    bencher.iter(|| rust_700c2384ba3d6175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_700C2384BA3D6175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_700c2384ba3d6175(regime);
                    bencher.iter(|| reference_700c2384ba3d6175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7042C53FBCC860BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7042c53fbcc860bd(regime);
                    bencher.iter(|| native_7042c53fbcc860bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7042C53FBCC860BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7042c53fbcc860bd(regime);
                    bencher.iter(|| rust_7042c53fbcc860bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7042C53FBCC860BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7042c53fbcc860bd(regime);
                    bencher.iter(|| reference_7042c53fbcc860bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82E78C2E4F0CF96A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82e78c2e4f0cf96a(regime);
                    bencher.iter(|| native_82e78c2e4f0cf96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82E78C2E4F0CF96A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82e78c2e4f0cf96a(regime);
                    bencher.iter(|| rust_82e78c2e4f0cf96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82E78C2E4F0CF96A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82e78c2e4f0cf96a(regime);
                    bencher.iter(|| reference_82e78c2e4f0cf96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5A24183D89DEFB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5a24183d89defb8(regime);
                    bencher.iter(|| native_a5a24183d89defb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5A24183D89DEFB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5a24183d89defb8(regime);
                    bencher.iter(|| rust_a5a24183d89defb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5A24183D89DEFB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5a24183d89defb8(regime);
                    bencher.iter(|| reference_a5a24183d89defb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B058FAA56DDE2B6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b058faa56dde2b6c(regime);
                    bencher.iter(|| native_b058faa56dde2b6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B058FAA56DDE2B6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b058faa56dde2b6c(regime);
                    bencher.iter(|| rust_b058faa56dde2b6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B058FAA56DDE2B6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b058faa56dde2b6c(regime);
                    bencher.iter(|| reference_b058faa56dde2b6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13F134FE99BAE70D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13f134fe99bae70d(regime);
                    bencher.iter(|| native_13f134fe99bae70d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13F134FE99BAE70D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13f134fe99bae70d(regime);
                    bencher.iter(|| rust_13f134fe99bae70d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13F134FE99BAE70D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13f134fe99bae70d(regime);
                    bencher.iter(|| reference_13f134fe99bae70d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B21F3522DC0C418B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b21f3522dc0c418b(regime);
                    bencher.iter(|| native_b21f3522dc0c418b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B21F3522DC0C418B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b21f3522dc0c418b(regime);
                    bencher.iter(|| rust_b21f3522dc0c418b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B21F3522DC0C418B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b21f3522dc0c418b(regime);
                    bencher.iter(|| reference_b21f3522dc0c418b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7349E9AD6ECDCD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7349e9ad6ecdcd1(regime);
                    bencher.iter(|| native_d7349e9ad6ecdcd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7349E9AD6ECDCD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7349e9ad6ecdcd1(regime);
                    bencher.iter(|| rust_d7349e9ad6ecdcd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7349E9AD6ECDCD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7349e9ad6ecdcd1(regime);
                    bencher.iter(|| reference_d7349e9ad6ecdcd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E96344F808D5BCBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e96344f808d5bcbd(regime);
                    bencher.iter(|| native_e96344f808d5bcbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E96344F808D5BCBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e96344f808d5bcbd(regime);
                    bencher.iter(|| rust_e96344f808d5bcbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E96344F808D5BCBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e96344f808d5bcbd(regime);
                    bencher.iter(|| reference_e96344f808d5bcbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37611F01802E9F4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37611f01802e9f4e(regime);
                    bencher.iter(|| rust_37611f01802e9f4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37611F01802E9F4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37611f01802e9f4e(regime);
                    bencher.iter(|| reference_37611f01802e9f4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63CADAA086032625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63cadaa086032625(regime);
                    bencher.iter(|| rust_63cadaa086032625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63CADAA086032625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63cadaa086032625(regime);
                    bencher.iter(|| reference_63cadaa086032625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC509F18B231F6E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc509f18b231f6e4(regime);
                    bencher.iter(|| rust_dc509f18b231f6e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC509F18B231F6E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc509f18b231f6e4(regime);
                    bencher.iter(|| reference_dc509f18b231f6e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6DFF259B7D255BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6dff259b7d255bd(regime);
                    bencher.iter(|| rust_f6dff259b7d255bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6DFF259B7D255BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6dff259b7d255bd(regime);
                    bencher.iter(|| reference_f6dff259b7d255bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD3E85A6E4947228.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd3e85a6e4947228(regime);
                    bencher.iter(|| rust_dd3e85a6e4947228(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD3E85A6E4947228.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd3e85a6e4947228(regime);
                    bencher.iter(|| reference_dd3e85a6e4947228(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_436D406FAA08D5E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_436d406faa08d5e1(regime);
                    bencher.iter(|| native_436d406faa08d5e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_436D406FAA08D5E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_436d406faa08d5e1(regime);
                    bencher.iter(|| rust_436d406faa08d5e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_436D406FAA08D5E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_436d406faa08d5e1(regime);
                    bencher.iter(|| reference_436d406faa08d5e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9513AC92FFF4E4D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9513ac92fff4e4d6(regime);
                    bencher.iter(|| native_9513ac92fff4e4d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9513AC92FFF4E4D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9513ac92fff4e4d6(regime);
                    bencher.iter(|| rust_9513ac92fff4e4d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9513AC92FFF4E4D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9513ac92fff4e4d6(regime);
                    bencher.iter(|| reference_9513ac92fff4e4d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_150F823D075E06BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_150f823d075e06bd(regime);
                    bencher.iter(|| rust_150f823d075e06bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_150F823D075E06BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_150f823d075e06bd(regime);
                    bencher.iter(|| reference_150f823d075e06bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CEE760955E8EB12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cee760955e8eb12(regime);
                    bencher.iter(|| rust_1cee760955e8eb12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CEE760955E8EB12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cee760955e8eb12(regime);
                    bencher.iter(|| reference_1cee760955e8eb12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23E86AB22FE6F73E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23e86ab22fe6f73e(regime);
                    bencher.iter(|| rust_23e86ab22fe6f73e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23E86AB22FE6F73E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23e86ab22fe6f73e(regime);
                    bencher.iter(|| reference_23e86ab22fe6f73e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CCDD74A8D3C1E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ccdd74a8d3c1e66(regime);
                    bencher.iter(|| rust_2ccdd74a8d3c1e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CCDD74A8D3C1E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ccdd74a8d3c1e66(regime);
                    bencher.iter(|| reference_2ccdd74a8d3c1e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32CB1C9C0DBB5F36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32cb1c9c0dbb5f36(regime);
                    bencher.iter(|| rust_32cb1c9c0dbb5f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32CB1C9C0DBB5F36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32cb1c9c0dbb5f36(regime);
                    bencher.iter(|| reference_32cb1c9c0dbb5f36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4086934EE157F65C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4086934ee157f65c(regime);
                    bencher.iter(|| rust_4086934ee157f65c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4086934EE157F65C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4086934ee157f65c(regime);
                    bencher.iter(|| reference_4086934ee157f65c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C4615D882BF890E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c4615d882bf890e(regime);
                    bencher.iter(|| rust_5c4615d882bf890e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C4615D882BF890E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c4615d882bf890e(regime);
                    bencher.iter(|| reference_5c4615d882bf890e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E702807C1A2D52C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e702807c1a2d52c(regime);
                    bencher.iter(|| rust_5e702807c1a2d52c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E702807C1A2D52C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e702807c1a2d52c(regime);
                    bencher.iter(|| reference_5e702807c1a2d52c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EE137A82CD711D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ee137a82cd711d0(regime);
                    bencher.iter(|| native_5ee137a82cd711d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EE137A82CD711D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ee137a82cd711d0(regime);
                    bencher.iter(|| rust_5ee137a82cd711d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EE137A82CD711D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ee137a82cd711d0(regime);
                    bencher.iter(|| reference_5ee137a82cd711d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C3D2F4DFD3B3F81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c3d2f4dfd3b3f81(regime);
                    bencher.iter(|| native_6c3d2f4dfd3b3f81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C3D2F4DFD3B3F81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c3d2f4dfd3b3f81(regime);
                    bencher.iter(|| rust_6c3d2f4dfd3b3f81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C3D2F4DFD3B3F81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c3d2f4dfd3b3f81(regime);
                    bencher.iter(|| reference_6c3d2f4dfd3b3f81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7419AA9F97E2C8A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7419aa9f97e2c8a7(regime);
                    bencher.iter(|| rust_7419aa9f97e2c8a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7419AA9F97E2C8A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7419aa9f97e2c8a7(regime);
                    bencher.iter(|| reference_7419aa9f97e2c8a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_760AE243512EC767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_760ae243512ec767(regime);
                    bencher.iter(|| native_760ae243512ec767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_760AE243512EC767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_760ae243512ec767(regime);
                    bencher.iter(|| rust_760ae243512ec767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_760AE243512EC767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_760ae243512ec767(regime);
                    bencher.iter(|| reference_760ae243512ec767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7AB76BFD06078D90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ab76bfd06078d90(regime);
                    bencher.iter(|| native_7ab76bfd06078d90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AB76BFD06078D90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ab76bfd06078d90(regime);
                    bencher.iter(|| rust_7ab76bfd06078d90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AB76BFD06078D90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ab76bfd06078d90(regime);
                    bencher.iter(|| reference_7ab76bfd06078d90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C0C4338A8EE3B24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c0c4338a8ee3b24(regime);
                    bencher.iter(|| rust_7c0c4338a8ee3b24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C0C4338A8EE3B24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c0c4338a8ee3b24(regime);
                    bencher.iter(|| reference_7c0c4338a8ee3b24(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5E9F4099CA45DCD0 , RUST_5E9F4099CA45DCD0 , REFERENCE_5E9F4099CA45DCD0 , NATIVE_64DB2869860690BE , RUST_64DB2869860690BE , REFERENCE_64DB2869860690BE , NATIVE_700C2384BA3D6175 , RUST_700C2384BA3D6175 , REFERENCE_700C2384BA3D6175 , NATIVE_7042C53FBCC860BD , RUST_7042C53FBCC860BD , REFERENCE_7042C53FBCC860BD , NATIVE_82E78C2E4F0CF96A , RUST_82E78C2E4F0CF96A , REFERENCE_82E78C2E4F0CF96A , NATIVE_A5A24183D89DEFB8 , RUST_A5A24183D89DEFB8 , REFERENCE_A5A24183D89DEFB8 , NATIVE_B058FAA56DDE2B6C , RUST_B058FAA56DDE2B6C , REFERENCE_B058FAA56DDE2B6C , NATIVE_13F134FE99BAE70D , RUST_13F134FE99BAE70D , REFERENCE_13F134FE99BAE70D , NATIVE_B21F3522DC0C418B , RUST_B21F3522DC0C418B , REFERENCE_B21F3522DC0C418B , NATIVE_D7349E9AD6ECDCD1 , RUST_D7349E9AD6ECDCD1 , REFERENCE_D7349E9AD6ECDCD1 , NATIVE_E96344F808D5BCBD , RUST_E96344F808D5BCBD , REFERENCE_E96344F808D5BCBD , RUST_37611F01802E9F4E , REFERENCE_37611F01802E9F4E , RUST_63CADAA086032625 , REFERENCE_63CADAA086032625 , RUST_DC509F18B231F6E4 , REFERENCE_DC509F18B231F6E4 , RUST_F6DFF259B7D255BD , REFERENCE_F6DFF259B7D255BD , RUST_DD3E85A6E4947228 , REFERENCE_DD3E85A6E4947228 , NATIVE_436D406FAA08D5E1 , RUST_436D406FAA08D5E1 , REFERENCE_436D406FAA08D5E1 , NATIVE_9513AC92FFF4E4D6 , RUST_9513AC92FFF4E4D6 , REFERENCE_9513AC92FFF4E4D6 , RUST_150F823D075E06BD , REFERENCE_150F823D075E06BD , RUST_1CEE760955E8EB12 , REFERENCE_1CEE760955E8EB12 , RUST_23E86AB22FE6F73E , REFERENCE_23E86AB22FE6F73E , RUST_2CCDD74A8D3C1E66 , REFERENCE_2CCDD74A8D3C1E66 , RUST_32CB1C9C0DBB5F36 , REFERENCE_32CB1C9C0DBB5F36 , RUST_4086934EE157F65C , REFERENCE_4086934EE157F65C , RUST_5C4615D882BF890E , REFERENCE_5C4615D882BF890E , RUST_5E702807C1A2D52C , REFERENCE_5E702807C1A2D52C , NATIVE_5EE137A82CD711D0 , RUST_5EE137A82CD711D0 , REFERENCE_5EE137A82CD711D0 , NATIVE_6C3D2F4DFD3B3F81 , RUST_6C3D2F4DFD3B3F81 , REFERENCE_6C3D2F4DFD3B3F81 , RUST_7419AA9F97E2C8A7 , REFERENCE_7419AA9F97E2C8A7 , NATIVE_760AE243512EC767 , RUST_760AE243512EC767 , REFERENCE_760AE243512EC767 , NATIVE_7AB76BFD06078D90 , RUST_7AB76BFD06078D90 , REFERENCE_7AB76BFD06078D90 , RUST_7C0C4338A8EE3B24 , REFERENCE_7C0C4338A8EE3B24] , } , } ,);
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
