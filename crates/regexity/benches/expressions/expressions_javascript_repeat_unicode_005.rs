//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_005";
regexity::regex!(
    Native0,
    "\\.\\/@@webpackAnalyzableChunk:([\\w-]+)@@",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\.\\/@@webpackAnalyzableChunk:([\\w-]+)@@",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "getbyrole\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "getbyrole\\(([^)]+)\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\"dependentsCount\":\"(?<dependentsCount>\\d+)\",",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\"dependentsCount\":\"(?<dependentsCount>\\d+)\",",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, " title=\"(.+)\"", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, " title=\"(.+)\"", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "NodeArray<(.+)>", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "NodeArray<(.+)>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "framelocator\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "framelocator\\(([^)]+)\\)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "test(.+)BuildId", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "test(.+)BuildId", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\[link:([\\w\\:\\/\\.\\-\\_\\(\\)\\?\\#\\=\\!\\~]+)\\]",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\[link:([\\w\\:\\/\\.\\-\\_\\(\\)\\?\\#\\=\\!\\~]+)\\]",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "newregex\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "newregex\\(([^)]+)\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\[example:([\\w\\_]+)\\]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\[example:([\\w\\_]+)\\]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "getbytestid\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "getbytestid\\(([^)]+)\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "locator\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "locator\\(([^)]+)\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "`([^`]+)`", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "`([^`]+)`", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "getbylabel\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "getbylabel\\(([^)]+)\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "Can't resolve '([^']+)'", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "Can't resolve '([^']+)'", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\{([^}]+)\\}", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\{([^}]+)\\}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "nth\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "nth\\(([^)]+)\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\(possible exports: (.+)\\)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(possible exports: (.+)\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\$\\{([^}]+)\\}", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\$\\{([^}]+)\\}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "__ASTRO_IMAGE_=\"([^\"]+)\"",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "__ASTRO_IMAGE_=\"([^\"]+)\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ":(\\d+)\\/", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ":(\\d+)\\/", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\{\\n\\/\\* \\[wrapped with (.+)\\] \\*",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\{\\n\\/\\* \\[wrapped with (.+)\\] \\*",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\*\\*(.+)\\*\\*", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\*\\*(.+)\\*\\*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "%(\\w+)%", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "%(\\w+)%", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "function\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "function\\(([^)]+)\\)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\{\\{([^{}]+)\\}\\}", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\{\\{([^{}]+)\\}\\}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "@prettier-placeholder-(\\d+)-id",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "@prettier-placeholder-(\\d+)-id", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "getbytext\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "getbytext\\(([^)]+)\\)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\[Snapshot\\]\\(([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\[Snapshot\\]\\(([^)]+)\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "__VITE_CSS_URL__([\\da-f]+)__",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "__VITE_CSS_URL__([\\da-f]+)__", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\n\\/\\/#region runtime code: (.+)\\n[\\s\\S]+?\\/\\/#endregion\\n",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\n\\/\\/#region runtime code: (.+)\\n[\\s\\S]+?\\/\\/#endregion\\n",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\[#(\\d+)]\\(https:\\/\\/github.com\\/([^/]+)\\/jest\\/([^/]+)\\/(\\d+)\\)",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\[#(\\d+)]\\(https:\\/\\/github.com\\/([^/]+)\\/jest\\/([^/]+)\\/(\\d+)\\)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6703usize,
        id: "29724170fe5858cb",
        pattern: "\\.\\/@@webpackAnalyzableChunk:([\\w-]+)@@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
        index: 13318usize,
        id: "310ebb0b603ca5c2",
        pattern: "getbyrole\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 287usize,
        id: "42ebc1873afe67a8",
        pattern: "\"dependentsCount\":\"(?<dependentsCount>\\d+)\",",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/release/steps/update-dependents-count.js",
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
        index: 246usize,
        id: "437d6281810dc300",
        pattern: " title=\"(.+)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 5024usize,
        id: "46b41837be19a41e",
        pattern: "NodeArray<(.+)>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tools/scripts/tsc/generate-ts-ast.ts",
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
        index: 13299usize,
        id: "46c85c3b87010fe4",
        pattern: "framelocator\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13803usize,
        id: "46e0ade7c9271ce4",
        pattern: "test(.+)BuildId",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/tools/downloadTestBrowsers.mjs",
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
        index: 7446usize,
        id: "52a437ad16ae5220",
        pattern: "\\[link:([\\w\\:\\/\\.\\-\\_\\(\\)\\?\\#\\=\\!\\~]+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/lesson.js",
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
        index: 13580usize,
        id: "626fdf6582508a54",
        pattern: "newregex\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7440usize,
        id: "891fcff4b0356bbb",
        pattern: "\\[example:([\\w\\_]+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/lesson.js",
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
        index: 13319usize,
        id: "935d1d0baa48cd75",
        pattern: "getbytestid\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13528usize,
        id: "9ab3be112c7cb033",
        pattern: "locator\\(([^)]+)\\)",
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
        index: 13032usize,
        id: "9bfb58e6d18ce911",
        pattern: "`([^`]+)`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/runtime.ts",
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
        index: 13317usize,
        id: "9daf0d7ca10e1dd0",
        pattern: "getbylabel\\(([^)]+)\\)",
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
        index: 4756usize,
        id: "b14daae6add523e5",
        pattern: "Can't resolve '([^']+)'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/ModuleNotFoundError.js",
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
        index: 8470usize,
        id: "b1708f7b735ec6ac",
        pattern: "\\{([^}]+)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/protocolFormatter.ts",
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
        index: 13592usize,
        id: "b83fad0ef5da2b8b",
        pattern: "nth\\(([^)]+)\\)",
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
        index: 6546usize,
        id: "bcc0476da942b212",
        pattern: "\\(possible exports: (.+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 6312usize,
        id: "bd623a0022a1c474",
        pattern: "\\$\\{([^}]+)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/events/error.ts",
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
        index: 12997usize,
        id: "c25d5ae02418be6c",
        pattern: "__ASTRO_IMAGE_=\"([^\"]+)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/runtime.ts",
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
        index: 3720usize,
        id: "c67bd001d008f95a",
        pattern: ":(\\d+)\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/logger.ts",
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
        index: 8497usize,
        id: "c8207794e08c3568",
        pattern: "\\{\\n\\/\\* \\[wrapped with (.+)\\] \\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 6561usize,
        id: "d6efcf2cf52e1d1b",
        pattern: "\\*\\*(.+)\\*\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/runtime.ts",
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
        index: 371usize,
        id: "d80376a255375150",
        pattern: "%(\\w+)%",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/process-messages/index.js",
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
        index: 13307usize,
        id: "dbdc5cee5e447bb7",
        pattern: "function\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-runtime-code.js",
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
        index: 8510usize,
        id: "dd70a3907f3c59ed",
        pattern: "\\{\\{([^{}]+)\\}\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/linter/interpolate.js",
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
        index: 4574usize,
        id: "dda17983888e4ff5",
        pattern: "@prettier-placeholder-(\\d+)-id",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/embed/css.js",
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
        index: 13320usize,
        id: "e36fb05fd9b45ad7",
        pattern: "getbytext\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7395usize,
        id: "e4aec3b807bc8ba5",
        pattern: "\\[Snapshot\\]\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 13004usize,
        id: "f1ddc4ed350bb2b5",
        pattern: "__VITE_CSS_URL__([\\da-f]+)__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 8082usize,
        id: "185fcfdb5194c031",
        pattern: "\\n\\/\\/#region runtime code: (.+)\\n[\\s\\S]+?\\/\\/#endregion\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-runtime-code.js",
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
        index: 7316usize,
        id: "4dbf4cb928fd4866",
        pattern: "\\[#(\\d+)]\\(https:\\/\\/github.com\\/([^/]+)\\/jest\\/([^/]+)\\/(\\d+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/checkChangelog.mjs",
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
    fn setup_native_29724170fe5858cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29724170FE5858CB,
        GROUP_NAME,
        "count_javascript_webpackanalyzablechunk_w_29724170fe5858cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29724170fe5858cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29724170fe5858cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29724170fe5858cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29724170fe5858cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29724170fe5858cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29724170fe5858cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29724170fe5858cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29724170fe5858cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_29724170fe5858cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29724170fe5858cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_29724170fe5858cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29724170fe5858cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29724170fe5858cb)]
    fn native_29724170fe5858cb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29724170fe5858cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29724170fe5858cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29724170FE5858CB,
        GROUP_NAME,
        "count_rust_webpackanalyzablechunk_w_29724170fe5858cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29724170fe5858cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29724170fe5858cb)]
    fn rust_29724170fe5858cb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29724170fe5858cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29724170fe5858cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29724170FE5858CB,
        GROUP_NAME,
        "count_rust_webpackanalyzablechunk_w_29724170fe5858cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29724170fe5858cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29724170fe5858cb)]
    fn reference_29724170fe5858cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29724170fe5858cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_310ebb0b603ca5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_310EBB0B603CA5C2,
        GROUP_NAME,
        "count_rust_getbyrole_310ebb0b603ca5c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_310ebb0b603ca5c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_310ebb0b603ca5c2)]
    fn rust_310ebb0b603ca5c2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_310ebb0b603ca5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_310ebb0b603ca5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_310EBB0B603CA5C2,
        GROUP_NAME,
        "count_rust_getbyrole_310ebb0b603ca5c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_310ebb0b603ca5c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_310ebb0b603ca5c2)]
    fn reference_310ebb0b603ca5c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_310ebb0b603ca5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42ebc1873afe67a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42EBC1873AFE67A8,
        GROUP_NAME,
        "count_javascript_dependentscount_dependentsco_42ebc1873afe67a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42ebc1873afe67a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42ebc1873afe67a8)]
    fn native_42ebc1873afe67a8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42ebc1873afe67a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42ebc1873afe67a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42EBC1873AFE67A8,
        GROUP_NAME,
        "count_rust_dependentscount_dependentsco_42ebc1873afe67a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42ebc1873afe67a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42ebc1873afe67a8)]
    fn rust_42ebc1873afe67a8(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42ebc1873afe67a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42ebc1873afe67a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42EBC1873AFE67A8,
        GROUP_NAME,
        "count_rust_dependentscount_dependentsco_42ebc1873afe67a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42ebc1873afe67a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42ebc1873afe67a8)]
    fn reference_42ebc1873afe67a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42ebc1873afe67a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_437d6281810dc300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_437D6281810DC300,
        GROUP_NAME,
        "count_javascript_title_437d6281810dc300"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_437d6281810dc300)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_437d6281810dc300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_437d6281810dc300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_437d6281810dc300)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_437d6281810dc300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_437d6281810dc300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_437d6281810dc300)]
    #[bench::zero_run(args = (7usize), setup = setup_native_437d6281810dc300)]
    #[bench::space_run(args = (8usize), setup = setup_native_437d6281810dc300)]
    #[bench::newline_run(args = (9usize), setup = setup_native_437d6281810dc300)]
    #[bench::alternating(args = (10usize), setup = setup_native_437d6281810dc300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_437d6281810dc300)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_437d6281810dc300)]
    fn native_437d6281810dc300(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_437d6281810dc300"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_437d6281810dc300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_437D6281810DC300, GROUP_NAME, "count_rust_title_437d6281810dc300")]
    #[bench::empty(args = (0usize), setup = setup_rust_437d6281810dc300)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_437d6281810dc300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_437d6281810dc300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_437d6281810dc300)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_437d6281810dc300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_437d6281810dc300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_437d6281810dc300)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_437d6281810dc300)]
    #[bench::space_run(args = (8usize), setup = setup_rust_437d6281810dc300)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_437d6281810dc300)]
    #[bench::alternating(args = (10usize), setup = setup_rust_437d6281810dc300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_437d6281810dc300)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_437d6281810dc300)]
    fn rust_437d6281810dc300(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_437d6281810dc300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_437d6281810dc300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_437D6281810DC300,
        GROUP_NAME,
        "count_rust_title_437d6281810dc300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_437d6281810dc300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_437d6281810dc300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_437d6281810dc300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_437d6281810dc300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_437d6281810dc300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_437d6281810dc300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_437d6281810dc300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_437d6281810dc300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_437d6281810dc300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_437d6281810dc300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_437d6281810dc300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_437d6281810dc300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_437d6281810dc300)]
    fn reference_437d6281810dc300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_437d6281810dc300"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46b41837be19a41e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46B41837BE19A41E,
        GROUP_NAME,
        "count_javascript_nodearray_46b41837be19a41e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46b41837be19a41e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46b41837be19a41e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46b41837be19a41e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46b41837be19a41e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46b41837be19a41e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46b41837be19a41e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46b41837be19a41e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46b41837be19a41e)]
    #[bench::space_run(args = (8usize), setup = setup_native_46b41837be19a41e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46b41837be19a41e)]
    #[bench::alternating(args = (10usize), setup = setup_native_46b41837be19a41e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46b41837be19a41e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46b41837be19a41e)]
    fn native_46b41837be19a41e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46b41837be19a41e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46b41837be19a41e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46B41837BE19A41E,
        GROUP_NAME,
        "count_rust_nodearray_46b41837be19a41e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46b41837be19a41e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46b41837be19a41e)]
    fn rust_46b41837be19a41e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46b41837be19a41e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46b41837be19a41e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46B41837BE19A41E,
        GROUP_NAME,
        "count_rust_nodearray_46b41837be19a41e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46b41837be19a41e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46b41837be19a41e)]
    fn reference_46b41837be19a41e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46b41837be19a41e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46c85c3b87010fe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46C85C3B87010FE4,
        GROUP_NAME,
        "count_rust_framelocator_46c85c3b87010fe4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46c85c3b87010fe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46c85c3b87010fe4)]
    fn rust_46c85c3b87010fe4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46c85c3b87010fe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46c85c3b87010fe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46C85C3B87010FE4,
        GROUP_NAME,
        "count_rust_framelocator_46c85c3b87010fe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46c85c3b87010fe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46c85c3b87010fe4)]
    fn reference_46c85c3b87010fe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46c85c3b87010fe4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46e0ade7c9271ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46E0ADE7C9271CE4,
        GROUP_NAME,
        "count_javascript_test_buildid_46e0ade7c9271ce4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::space_run(args = (8usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::alternating(args = (10usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46e0ade7c9271ce4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46e0ade7c9271ce4)]
    fn native_46e0ade7c9271ce4(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46e0ade7c9271ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46e0ade7c9271ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46E0ADE7C9271CE4,
        GROUP_NAME,
        "count_rust_test_buildid_46e0ade7c9271ce4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46e0ade7c9271ce4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46e0ade7c9271ce4)]
    fn rust_46e0ade7c9271ce4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46e0ade7c9271ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46e0ade7c9271ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46E0ADE7C9271CE4,
        GROUP_NAME,
        "count_rust_test_buildid_46e0ade7c9271ce4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46e0ade7c9271ce4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46e0ade7c9271ce4)]
    fn reference_46e0ade7c9271ce4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46e0ade7c9271ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52a437ad16ae5220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52A437AD16AE5220,
        GROUP_NAME,
        "count_javascript_link_w_52a437ad16ae5220"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::space_run(args = (8usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::alternating(args = (10usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52a437ad16ae5220)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52a437ad16ae5220)]
    fn native_52a437ad16ae5220(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52a437ad16ae5220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52a437ad16ae5220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52A437AD16AE5220,
        GROUP_NAME,
        "count_rust_link_w_52a437ad16ae5220"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52a437ad16ae5220)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52a437ad16ae5220)]
    fn rust_52a437ad16ae5220(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52a437ad16ae5220"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52a437ad16ae5220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52A437AD16AE5220,
        GROUP_NAME,
        "count_rust_link_w_52a437ad16ae5220"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52a437ad16ae5220)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52a437ad16ae5220)]
    fn reference_52a437ad16ae5220(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52a437ad16ae5220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_626fdf6582508a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_626FDF6582508A54,
        GROUP_NAME,
        "count_rust_newregex_626fdf6582508a54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_626fdf6582508a54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_626fdf6582508a54)]
    fn rust_626fdf6582508a54(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_626fdf6582508a54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_626fdf6582508a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_626FDF6582508A54,
        GROUP_NAME,
        "count_rust_newregex_626fdf6582508a54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_626fdf6582508a54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_626fdf6582508a54)]
    fn reference_626fdf6582508a54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_626fdf6582508a54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_891fcff4b0356bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_891FCFF4B0356BBB,
        GROUP_NAME,
        "count_javascript_example_w_891fcff4b0356bbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_891fcff4b0356bbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_891fcff4b0356bbb)]
    fn native_891fcff4b0356bbb(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_891fcff4b0356bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_891fcff4b0356bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_891FCFF4B0356BBB,
        GROUP_NAME,
        "count_rust_example_w_891fcff4b0356bbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_891fcff4b0356bbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_891fcff4b0356bbb)]
    fn rust_891fcff4b0356bbb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_891fcff4b0356bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_891fcff4b0356bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_891FCFF4B0356BBB,
        GROUP_NAME,
        "count_rust_example_w_891fcff4b0356bbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_891fcff4b0356bbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_891fcff4b0356bbb)]
    fn reference_891fcff4b0356bbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_891fcff4b0356bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_935d1d0baa48cd75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_935D1D0BAA48CD75,
        GROUP_NAME,
        "count_rust_getbytestid_935d1d0baa48cd75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_935d1d0baa48cd75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_935d1d0baa48cd75)]
    fn rust_935d1d0baa48cd75(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_935d1d0baa48cd75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_935d1d0baa48cd75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_935D1D0BAA48CD75,
        GROUP_NAME,
        "count_rust_getbytestid_935d1d0baa48cd75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_935d1d0baa48cd75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_935d1d0baa48cd75)]
    fn reference_935d1d0baa48cd75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_935d1d0baa48cd75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ab3be112c7cb033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AB3BE112C7CB033,
        GROUP_NAME,
        "count_rust_locator_9ab3be112c7cb033"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ab3be112c7cb033)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ab3be112c7cb033)]
    fn rust_9ab3be112c7cb033(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ab3be112c7cb033"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ab3be112c7cb033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AB3BE112C7CB033,
        GROUP_NAME,
        "count_rust_locator_9ab3be112c7cb033"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ab3be112c7cb033)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ab3be112c7cb033)]
    fn reference_9ab3be112c7cb033(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ab3be112c7cb033"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bfb58e6d18ce911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BFB58E6D18CE911,
        GROUP_NAME,
        "count_rust_pattern_9bfb58e6d18ce911"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bfb58e6d18ce911)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bfb58e6d18ce911)]
    fn rust_9bfb58e6d18ce911(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bfb58e6d18ce911"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bfb58e6d18ce911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BFB58E6D18CE911,
        GROUP_NAME,
        "count_rust_pattern_9bfb58e6d18ce911"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bfb58e6d18ce911)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bfb58e6d18ce911)]
    fn reference_9bfb58e6d18ce911(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bfb58e6d18ce911"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9daf0d7ca10e1dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DAF0D7CA10E1DD0,
        GROUP_NAME,
        "count_rust_getbylabel_9daf0d7ca10e1dd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9daf0d7ca10e1dd0)]
    fn rust_9daf0d7ca10e1dd0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9daf0d7ca10e1dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9daf0d7ca10e1dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DAF0D7CA10E1DD0,
        GROUP_NAME,
        "count_rust_getbylabel_9daf0d7ca10e1dd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9daf0d7ca10e1dd0)]
    fn reference_9daf0d7ca10e1dd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9daf0d7ca10e1dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b14daae6add523e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B14DAAE6ADD523E5,
        GROUP_NAME,
        "count_rust_can_t_resolve_b14daae6add523e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b14daae6add523e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b14daae6add523e5)]
    fn rust_b14daae6add523e5(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b14daae6add523e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b14daae6add523e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B14DAAE6ADD523E5,
        GROUP_NAME,
        "count_rust_can_t_resolve_b14daae6add523e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b14daae6add523e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b14daae6add523e5)]
    fn reference_b14daae6add523e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b14daae6add523e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1708f7b735ec6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1708F7B735EC6AC,
        GROUP_NAME,
        "count_rust_pattern_b1708f7b735ec6ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1708f7b735ec6ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1708f7b735ec6ac)]
    fn rust_b1708f7b735ec6ac(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1708f7b735ec6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1708f7b735ec6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1708F7B735EC6AC,
        GROUP_NAME,
        "count_rust_pattern_b1708f7b735ec6ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1708f7b735ec6ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1708f7b735ec6ac)]
    fn reference_b1708f7b735ec6ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1708f7b735ec6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b83fad0ef5da2b8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B83FAD0EF5DA2B8B, GROUP_NAME, "count_rust_nth_b83fad0ef5da2b8b")]
    #[bench::empty(args = (0usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b83fad0ef5da2b8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b83fad0ef5da2b8b)]
    fn rust_b83fad0ef5da2b8b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b83fad0ef5da2b8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b83fad0ef5da2b8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B83FAD0EF5DA2B8B,
        GROUP_NAME,
        "count_rust_nth_b83fad0ef5da2b8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b83fad0ef5da2b8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b83fad0ef5da2b8b)]
    fn reference_b83fad0ef5da2b8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b83fad0ef5da2b8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bcc0476da942b212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCC0476DA942B212,
        GROUP_NAME,
        "count_javascript_possible_exports_bcc0476da942b212"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bcc0476da942b212)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bcc0476da942b212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bcc0476da942b212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bcc0476da942b212)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bcc0476da942b212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bcc0476da942b212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bcc0476da942b212)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bcc0476da942b212)]
    #[bench::space_run(args = (8usize), setup = setup_native_bcc0476da942b212)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bcc0476da942b212)]
    #[bench::alternating(args = (10usize), setup = setup_native_bcc0476da942b212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bcc0476da942b212)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bcc0476da942b212)]
    fn native_bcc0476da942b212(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bcc0476da942b212"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcc0476da942b212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCC0476DA942B212,
        GROUP_NAME,
        "count_rust_possible_exports_bcc0476da942b212"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcc0476da942b212)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcc0476da942b212)]
    fn rust_bcc0476da942b212(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcc0476da942b212"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcc0476da942b212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCC0476DA942B212,
        GROUP_NAME,
        "count_rust_possible_exports_bcc0476da942b212"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcc0476da942b212)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcc0476da942b212)]
    fn reference_bcc0476da942b212(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcc0476da942b212"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd623a0022a1c474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD623A0022A1C474,
        GROUP_NAME,
        "count_rust_pattern_bd623a0022a1c474"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd623a0022a1c474)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd623a0022a1c474)]
    fn rust_bd623a0022a1c474(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd623a0022a1c474"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd623a0022a1c474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD623A0022A1C474,
        GROUP_NAME,
        "count_rust_pattern_bd623a0022a1c474"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd623a0022a1c474)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd623a0022a1c474)]
    fn reference_bd623a0022a1c474(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd623a0022a1c474"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c25d5ae02418be6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C25D5AE02418BE6C,
        GROUP_NAME,
        "count_rust_astro_image_c25d5ae02418be6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c25d5ae02418be6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c25d5ae02418be6c)]
    fn rust_c25d5ae02418be6c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c25d5ae02418be6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c25d5ae02418be6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C25D5AE02418BE6C,
        GROUP_NAME,
        "count_rust_astro_image_c25d5ae02418be6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c25d5ae02418be6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c25d5ae02418be6c)]
    fn reference_c25d5ae02418be6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c25d5ae02418be6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c67bd001d008f95a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C67BD001D008F95A,
        GROUP_NAME,
        "count_javascript_d_c67bd001d008f95a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c67bd001d008f95a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c67bd001d008f95a)]
    fn native_c67bd001d008f95a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c67bd001d008f95a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c67bd001d008f95a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C67BD001D008F95A, GROUP_NAME, "count_rust_d_c67bd001d008f95a")]
    #[bench::empty(args = (0usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c67bd001d008f95a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c67bd001d008f95a)]
    fn rust_c67bd001d008f95a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c67bd001d008f95a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c67bd001d008f95a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C67BD001D008F95A,
        GROUP_NAME,
        "count_rust_d_c67bd001d008f95a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c67bd001d008f95a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c67bd001d008f95a)]
    fn reference_c67bd001d008f95a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c67bd001d008f95a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8207794e08c3568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8207794E08C3568,
        GROUP_NAME,
        "count_javascript_n_wrapped_with_c8207794e08c3568"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8207794e08c3568)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8207794e08c3568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8207794e08c3568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8207794e08c3568)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8207794e08c3568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8207794e08c3568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8207794e08c3568)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8207794e08c3568)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8207794e08c3568)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8207794e08c3568)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8207794e08c3568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8207794e08c3568)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8207794e08c3568)]
    fn native_c8207794e08c3568(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8207794e08c3568"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8207794e08c3568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8207794E08C3568,
        GROUP_NAME,
        "count_rust_n_wrapped_with_c8207794e08c3568"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8207794e08c3568)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8207794e08c3568)]
    fn rust_c8207794e08c3568(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8207794e08c3568"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8207794e08c3568(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8207794E08C3568,
        GROUP_NAME,
        "count_rust_n_wrapped_with_c8207794e08c3568"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8207794e08c3568)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8207794e08c3568)]
    fn reference_c8207794e08c3568(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8207794e08c3568"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6efcf2cf52e1d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6EFCF2CF52E1D1B,
        GROUP_NAME,
        "count_javascript_pattern_d6efcf2cf52e1d1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6efcf2cf52e1d1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6efcf2cf52e1d1b)]
    fn native_d6efcf2cf52e1d1b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6efcf2cf52e1d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6efcf2cf52e1d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6EFCF2CF52E1D1B,
        GROUP_NAME,
        "count_rust_pattern_d6efcf2cf52e1d1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6efcf2cf52e1d1b)]
    fn rust_d6efcf2cf52e1d1b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6efcf2cf52e1d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6efcf2cf52e1d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6EFCF2CF52E1D1B,
        GROUP_NAME,
        "count_rust_pattern_d6efcf2cf52e1d1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6efcf2cf52e1d1b)]
    fn reference_d6efcf2cf52e1d1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6efcf2cf52e1d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d80376a255375150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D80376A255375150,
        GROUP_NAME,
        "count_javascript_w_d80376a255375150"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d80376a255375150)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d80376a255375150)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d80376a255375150)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d80376a255375150)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d80376a255375150)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d80376a255375150)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d80376a255375150)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d80376a255375150)]
    #[bench::space_run(args = (8usize), setup = setup_native_d80376a255375150)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d80376a255375150)]
    #[bench::alternating(args = (10usize), setup = setup_native_d80376a255375150)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d80376a255375150)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d80376a255375150)]
    fn native_d80376a255375150(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d80376a255375150"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d80376a255375150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D80376A255375150, GROUP_NAME, "count_rust_w_d80376a255375150")]
    #[bench::empty(args = (0usize), setup = setup_rust_d80376a255375150)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d80376a255375150)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d80376a255375150)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d80376a255375150)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d80376a255375150)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d80376a255375150)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d80376a255375150)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d80376a255375150)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d80376a255375150)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d80376a255375150)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d80376a255375150)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d80376a255375150)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d80376a255375150)]
    fn rust_d80376a255375150(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d80376a255375150"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d80376a255375150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D80376A255375150,
        GROUP_NAME,
        "count_rust_w_d80376a255375150"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d80376a255375150)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d80376a255375150)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d80376a255375150)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d80376a255375150)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d80376a255375150)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d80376a255375150)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d80376a255375150)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d80376a255375150)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d80376a255375150)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d80376a255375150)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d80376a255375150)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d80376a255375150)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d80376a255375150)]
    fn reference_d80376a255375150(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d80376a255375150"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbdc5cee5e447bb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBDC5CEE5E447BB7,
        GROUP_NAME,
        "count_rust_function_dbdc5cee5e447bb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbdc5cee5e447bb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbdc5cee5e447bb7)]
    fn rust_dbdc5cee5e447bb7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbdc5cee5e447bb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbdc5cee5e447bb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBDC5CEE5E447BB7,
        GROUP_NAME,
        "count_rust_function_dbdc5cee5e447bb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbdc5cee5e447bb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbdc5cee5e447bb7)]
    fn reference_dbdc5cee5e447bb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbdc5cee5e447bb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd70a3907f3c59ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD70A3907F3C59ED,
        GROUP_NAME,
        "count_rust_pattern_dd70a3907f3c59ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd70a3907f3c59ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd70a3907f3c59ed)]
    fn rust_dd70a3907f3c59ed(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd70a3907f3c59ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd70a3907f3c59ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD70A3907F3C59ED,
        GROUP_NAME,
        "count_rust_pattern_dd70a3907f3c59ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd70a3907f3c59ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd70a3907f3c59ed)]
    fn reference_dd70a3907f3c59ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd70a3907f3c59ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dda17983888e4ff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDA17983888E4FF5,
        GROUP_NAME,
        "count_javascript_prettier_placeholder_d_id_dda17983888e4ff5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::space_run(args = (8usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::alternating(args = (10usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dda17983888e4ff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dda17983888e4ff5)]
    fn native_dda17983888e4ff5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dda17983888e4ff5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dda17983888e4ff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDA17983888E4FF5,
        GROUP_NAME,
        "count_rust_prettier_placeholder_d_id_dda17983888e4ff5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dda17983888e4ff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dda17983888e4ff5)]
    fn rust_dda17983888e4ff5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dda17983888e4ff5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dda17983888e4ff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDA17983888E4FF5,
        GROUP_NAME,
        "count_rust_prettier_placeholder_d_id_dda17983888e4ff5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dda17983888e4ff5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dda17983888e4ff5)]
    fn reference_dda17983888e4ff5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dda17983888e4ff5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e36fb05fd9b45ad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E36FB05FD9B45AD7,
        GROUP_NAME,
        "count_rust_getbytext_e36fb05fd9b45ad7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e36fb05fd9b45ad7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e36fb05fd9b45ad7)]
    fn rust_e36fb05fd9b45ad7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e36fb05fd9b45ad7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e36fb05fd9b45ad7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E36FB05FD9B45AD7,
        GROUP_NAME,
        "count_rust_getbytext_e36fb05fd9b45ad7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e36fb05fd9b45ad7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e36fb05fd9b45ad7)]
    fn reference_e36fb05fd9b45ad7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e36fb05fd9b45ad7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4aec3b807bc8ba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4AEC3B807BC8BA5,
        GROUP_NAME,
        "count_rust_snapshot_e4aec3b807bc8ba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4aec3b807bc8ba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4aec3b807bc8ba5)]
    fn rust_e4aec3b807bc8ba5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4aec3b807bc8ba5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4aec3b807bc8ba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4AEC3B807BC8BA5,
        GROUP_NAME,
        "count_rust_snapshot_e4aec3b807bc8ba5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4aec3b807bc8ba5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4aec3b807bc8ba5)]
    fn reference_e4aec3b807bc8ba5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4aec3b807bc8ba5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1ddc4ed350bb2b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1DDC4ED350BB2B5,
        GROUP_NAME,
        "count_javascript_vite_css_url_da_f1ddc4ed350bb2b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1ddc4ed350bb2b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1ddc4ed350bb2b5)]
    fn native_f1ddc4ed350bb2b5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1ddc4ed350bb2b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1ddc4ed350bb2b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1DDC4ED350BB2B5,
        GROUP_NAME,
        "count_rust_vite_css_url_da_f1ddc4ed350bb2b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1ddc4ed350bb2b5)]
    fn rust_f1ddc4ed350bb2b5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1ddc4ed350bb2b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1ddc4ed350bb2b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1DDC4ED350BB2B5,
        GROUP_NAME,
        "count_rust_vite_css_url_da_f1ddc4ed350bb2b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1ddc4ed350bb2b5)]
    fn reference_f1ddc4ed350bb2b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1ddc4ed350bb2b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_185fcfdb5194c031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_185FCFDB5194C031,
        GROUP_NAME,
        "count_javascript_n_region_runtime_code_185fcfdb5194c031"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::zero_run(args = (7usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::space_run(args = (8usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::newline_run(args = (9usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::alternating(args = (10usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_185fcfdb5194c031)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_185fcfdb5194c031)]
    fn native_185fcfdb5194c031(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_185fcfdb5194c031"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_185fcfdb5194c031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_185FCFDB5194C031,
        GROUP_NAME,
        "count_rust_n_region_runtime_code_185fcfdb5194c031"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::space_run(args = (8usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::alternating(args = (10usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_185fcfdb5194c031)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_185fcfdb5194c031)]
    fn rust_185fcfdb5194c031(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_185fcfdb5194c031"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_185fcfdb5194c031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_185FCFDB5194C031,
        GROUP_NAME,
        "count_rust_n_region_runtime_code_185fcfdb5194c031"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_185fcfdb5194c031)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_185fcfdb5194c031)]
    fn reference_185fcfdb5194c031(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_185fcfdb5194c031"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dbf4cb928fd4866(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DBF4CB928FD4866,
        GROUP_NAME,
        "count_javascript_d_https_github_com_4dbf4cb928fd4866"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dbf4cb928fd4866)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dbf4cb928fd4866)]
    fn native_4dbf4cb928fd4866(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dbf4cb928fd4866"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dbf4cb928fd4866(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DBF4CB928FD4866,
        GROUP_NAME,
        "count_rust_d_https_github_com_4dbf4cb928fd4866"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dbf4cb928fd4866)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dbf4cb928fd4866)]
    fn rust_4dbf4cb928fd4866(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dbf4cb928fd4866"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dbf4cb928fd4866(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DBF4CB928FD4866,
        GROUP_NAME,
        "count_rust_d_https_github_com_4dbf4cb928fd4866"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dbf4cb928fd4866)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dbf4cb928fd4866)]
    fn reference_4dbf4cb928fd4866(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dbf4cb928fd4866"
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
                criterion::BenchmarkId::new(NATIVE_29724170FE5858CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29724170fe5858cb(regime);
                    bencher.iter(|| native_29724170fe5858cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29724170FE5858CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29724170fe5858cb(regime);
                    bencher.iter(|| rust_29724170fe5858cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29724170FE5858CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29724170fe5858cb(regime);
                    bencher.iter(|| reference_29724170fe5858cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_310EBB0B603CA5C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_310ebb0b603ca5c2(regime);
                    bencher.iter(|| rust_310ebb0b603ca5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_310EBB0B603CA5C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_310ebb0b603ca5c2(regime);
                    bencher.iter(|| reference_310ebb0b603ca5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42EBC1873AFE67A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42ebc1873afe67a8(regime);
                    bencher.iter(|| native_42ebc1873afe67a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42EBC1873AFE67A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42ebc1873afe67a8(regime);
                    bencher.iter(|| rust_42ebc1873afe67a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42EBC1873AFE67A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42ebc1873afe67a8(regime);
                    bencher.iter(|| reference_42ebc1873afe67a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_437D6281810DC300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_437d6281810dc300(regime);
                    bencher.iter(|| native_437d6281810dc300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_437D6281810DC300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_437d6281810dc300(regime);
                    bencher.iter(|| rust_437d6281810dc300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_437D6281810DC300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_437d6281810dc300(regime);
                    bencher.iter(|| reference_437d6281810dc300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46B41837BE19A41E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46b41837be19a41e(regime);
                    bencher.iter(|| native_46b41837be19a41e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46B41837BE19A41E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46b41837be19a41e(regime);
                    bencher.iter(|| rust_46b41837be19a41e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46B41837BE19A41E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46b41837be19a41e(regime);
                    bencher.iter(|| reference_46b41837be19a41e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46C85C3B87010FE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46c85c3b87010fe4(regime);
                    bencher.iter(|| rust_46c85c3b87010fe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46C85C3B87010FE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46c85c3b87010fe4(regime);
                    bencher.iter(|| reference_46c85c3b87010fe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46E0ADE7C9271CE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46e0ade7c9271ce4(regime);
                    bencher.iter(|| native_46e0ade7c9271ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46E0ADE7C9271CE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46e0ade7c9271ce4(regime);
                    bencher.iter(|| rust_46e0ade7c9271ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46E0ADE7C9271CE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46e0ade7c9271ce4(regime);
                    bencher.iter(|| reference_46e0ade7c9271ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52A437AD16AE5220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52a437ad16ae5220(regime);
                    bencher.iter(|| native_52a437ad16ae5220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52A437AD16AE5220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52a437ad16ae5220(regime);
                    bencher.iter(|| rust_52a437ad16ae5220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52A437AD16AE5220.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52a437ad16ae5220(regime);
                    bencher.iter(|| reference_52a437ad16ae5220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_626FDF6582508A54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_626fdf6582508a54(regime);
                    bencher.iter(|| rust_626fdf6582508a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_626FDF6582508A54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_626fdf6582508a54(regime);
                    bencher.iter(|| reference_626fdf6582508a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_891FCFF4B0356BBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_891fcff4b0356bbb(regime);
                    bencher.iter(|| native_891fcff4b0356bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_891FCFF4B0356BBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_891fcff4b0356bbb(regime);
                    bencher.iter(|| rust_891fcff4b0356bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_891FCFF4B0356BBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_891fcff4b0356bbb(regime);
                    bencher.iter(|| reference_891fcff4b0356bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_935D1D0BAA48CD75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_935d1d0baa48cd75(regime);
                    bencher.iter(|| rust_935d1d0baa48cd75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_935D1D0BAA48CD75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_935d1d0baa48cd75(regime);
                    bencher.iter(|| reference_935d1d0baa48cd75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AB3BE112C7CB033.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ab3be112c7cb033(regime);
                    bencher.iter(|| rust_9ab3be112c7cb033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AB3BE112C7CB033.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ab3be112c7cb033(regime);
                    bencher.iter(|| reference_9ab3be112c7cb033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BFB58E6D18CE911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bfb58e6d18ce911(regime);
                    bencher.iter(|| rust_9bfb58e6d18ce911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BFB58E6D18CE911.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bfb58e6d18ce911(regime);
                    bencher.iter(|| reference_9bfb58e6d18ce911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DAF0D7CA10E1DD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9daf0d7ca10e1dd0(regime);
                    bencher.iter(|| rust_9daf0d7ca10e1dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DAF0D7CA10E1DD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9daf0d7ca10e1dd0(regime);
                    bencher.iter(|| reference_9daf0d7ca10e1dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B14DAAE6ADD523E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b14daae6add523e5(regime);
                    bencher.iter(|| rust_b14daae6add523e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B14DAAE6ADD523E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b14daae6add523e5(regime);
                    bencher.iter(|| reference_b14daae6add523e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1708F7B735EC6AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1708f7b735ec6ac(regime);
                    bencher.iter(|| rust_b1708f7b735ec6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1708F7B735EC6AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1708f7b735ec6ac(regime);
                    bencher.iter(|| reference_b1708f7b735ec6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B83FAD0EF5DA2B8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b83fad0ef5da2b8b(regime);
                    bencher.iter(|| rust_b83fad0ef5da2b8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B83FAD0EF5DA2B8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b83fad0ef5da2b8b(regime);
                    bencher.iter(|| reference_b83fad0ef5da2b8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCC0476DA942B212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bcc0476da942b212(regime);
                    bencher.iter(|| native_bcc0476da942b212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCC0476DA942B212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcc0476da942b212(regime);
                    bencher.iter(|| rust_bcc0476da942b212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCC0476DA942B212.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcc0476da942b212(regime);
                    bencher.iter(|| reference_bcc0476da942b212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD623A0022A1C474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd623a0022a1c474(regime);
                    bencher.iter(|| rust_bd623a0022a1c474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD623A0022A1C474.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd623a0022a1c474(regime);
                    bencher.iter(|| reference_bd623a0022a1c474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C25D5AE02418BE6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c25d5ae02418be6c(regime);
                    bencher.iter(|| rust_c25d5ae02418be6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C25D5AE02418BE6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c25d5ae02418be6c(regime);
                    bencher.iter(|| reference_c25d5ae02418be6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C67BD001D008F95A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c67bd001d008f95a(regime);
                    bencher.iter(|| native_c67bd001d008f95a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C67BD001D008F95A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c67bd001d008f95a(regime);
                    bencher.iter(|| rust_c67bd001d008f95a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C67BD001D008F95A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c67bd001d008f95a(regime);
                    bencher.iter(|| reference_c67bd001d008f95a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8207794E08C3568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8207794e08c3568(regime);
                    bencher.iter(|| native_c8207794e08c3568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8207794E08C3568.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8207794e08c3568(regime);
                    bencher.iter(|| rust_c8207794e08c3568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8207794E08C3568.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8207794e08c3568(regime);
                    bencher.iter(|| reference_c8207794e08c3568(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6EFCF2CF52E1D1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6efcf2cf52e1d1b(regime);
                    bencher.iter(|| native_d6efcf2cf52e1d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6EFCF2CF52E1D1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6efcf2cf52e1d1b(regime);
                    bencher.iter(|| rust_d6efcf2cf52e1d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6EFCF2CF52E1D1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6efcf2cf52e1d1b(regime);
                    bencher.iter(|| reference_d6efcf2cf52e1d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D80376A255375150.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d80376a255375150(regime);
                    bencher.iter(|| native_d80376a255375150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D80376A255375150.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d80376a255375150(regime);
                    bencher.iter(|| rust_d80376a255375150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D80376A255375150.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d80376a255375150(regime);
                    bencher.iter(|| reference_d80376a255375150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBDC5CEE5E447BB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbdc5cee5e447bb7(regime);
                    bencher.iter(|| rust_dbdc5cee5e447bb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBDC5CEE5E447BB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbdc5cee5e447bb7(regime);
                    bencher.iter(|| reference_dbdc5cee5e447bb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD70A3907F3C59ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd70a3907f3c59ed(regime);
                    bencher.iter(|| rust_dd70a3907f3c59ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD70A3907F3C59ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd70a3907f3c59ed(regime);
                    bencher.iter(|| reference_dd70a3907f3c59ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDA17983888E4FF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dda17983888e4ff5(regime);
                    bencher.iter(|| native_dda17983888e4ff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDA17983888E4FF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dda17983888e4ff5(regime);
                    bencher.iter(|| rust_dda17983888e4ff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDA17983888E4FF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dda17983888e4ff5(regime);
                    bencher.iter(|| reference_dda17983888e4ff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E36FB05FD9B45AD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e36fb05fd9b45ad7(regime);
                    bencher.iter(|| rust_e36fb05fd9b45ad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E36FB05FD9B45AD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e36fb05fd9b45ad7(regime);
                    bencher.iter(|| reference_e36fb05fd9b45ad7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4AEC3B807BC8BA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4aec3b807bc8ba5(regime);
                    bencher.iter(|| rust_e4aec3b807bc8ba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4AEC3B807BC8BA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4aec3b807bc8ba5(regime);
                    bencher.iter(|| reference_e4aec3b807bc8ba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1DDC4ED350BB2B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1ddc4ed350bb2b5(regime);
                    bencher.iter(|| native_f1ddc4ed350bb2b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1DDC4ED350BB2B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1ddc4ed350bb2b5(regime);
                    bencher.iter(|| rust_f1ddc4ed350bb2b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1DDC4ED350BB2B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1ddc4ed350bb2b5(regime);
                    bencher.iter(|| reference_f1ddc4ed350bb2b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_185FCFDB5194C031.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_185fcfdb5194c031(regime);
                    bencher.iter(|| native_185fcfdb5194c031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_185FCFDB5194C031.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_185fcfdb5194c031(regime);
                    bencher.iter(|| rust_185fcfdb5194c031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_185FCFDB5194C031.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_185fcfdb5194c031(regime);
                    bencher.iter(|| reference_185fcfdb5194c031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DBF4CB928FD4866.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dbf4cb928fd4866(regime);
                    bencher.iter(|| native_4dbf4cb928fd4866(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DBF4CB928FD4866.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dbf4cb928fd4866(regime);
                    bencher.iter(|| rust_4dbf4cb928fd4866(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DBF4CB928FD4866.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dbf4cb928fd4866(regime);
                    bencher.iter(|| reference_4dbf4cb928fd4866(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_29724170FE5858CB , RUST_29724170FE5858CB , REFERENCE_29724170FE5858CB , RUST_310EBB0B603CA5C2 , REFERENCE_310EBB0B603CA5C2 , NATIVE_42EBC1873AFE67A8 , RUST_42EBC1873AFE67A8 , REFERENCE_42EBC1873AFE67A8 , NATIVE_437D6281810DC300 , RUST_437D6281810DC300 , REFERENCE_437D6281810DC300 , NATIVE_46B41837BE19A41E , RUST_46B41837BE19A41E , REFERENCE_46B41837BE19A41E , RUST_46C85C3B87010FE4 , REFERENCE_46C85C3B87010FE4 , NATIVE_46E0ADE7C9271CE4 , RUST_46E0ADE7C9271CE4 , REFERENCE_46E0ADE7C9271CE4 , NATIVE_52A437AD16AE5220 , RUST_52A437AD16AE5220 , REFERENCE_52A437AD16AE5220 , RUST_626FDF6582508A54 , REFERENCE_626FDF6582508A54 , NATIVE_891FCFF4B0356BBB , RUST_891FCFF4B0356BBB , REFERENCE_891FCFF4B0356BBB , RUST_935D1D0BAA48CD75 , REFERENCE_935D1D0BAA48CD75 , RUST_9AB3BE112C7CB033 , REFERENCE_9AB3BE112C7CB033 , RUST_9BFB58E6D18CE911 , REFERENCE_9BFB58E6D18CE911 , RUST_9DAF0D7CA10E1DD0 , REFERENCE_9DAF0D7CA10E1DD0 , RUST_B14DAAE6ADD523E5 , REFERENCE_B14DAAE6ADD523E5 , RUST_B1708F7B735EC6AC , REFERENCE_B1708F7B735EC6AC , RUST_B83FAD0EF5DA2B8B , REFERENCE_B83FAD0EF5DA2B8B , NATIVE_BCC0476DA942B212 , RUST_BCC0476DA942B212 , REFERENCE_BCC0476DA942B212 , RUST_BD623A0022A1C474 , REFERENCE_BD623A0022A1C474 , RUST_C25D5AE02418BE6C , REFERENCE_C25D5AE02418BE6C , NATIVE_C67BD001D008F95A , RUST_C67BD001D008F95A , REFERENCE_C67BD001D008F95A , NATIVE_C8207794E08C3568 , RUST_C8207794E08C3568 , REFERENCE_C8207794E08C3568 , NATIVE_D6EFCF2CF52E1D1B , RUST_D6EFCF2CF52E1D1B , REFERENCE_D6EFCF2CF52E1D1B , NATIVE_D80376A255375150 , RUST_D80376A255375150 , REFERENCE_D80376A255375150 , RUST_DBDC5CEE5E447BB7 , REFERENCE_DBDC5CEE5E447BB7 , RUST_DD70A3907F3C59ED , REFERENCE_DD70A3907F3C59ED , NATIVE_DDA17983888E4FF5 , RUST_DDA17983888E4FF5 , REFERENCE_DDA17983888E4FF5 , RUST_E36FB05FD9B45AD7 , REFERENCE_E36FB05FD9B45AD7 , RUST_E4AEC3B807BC8BA5 , REFERENCE_E4AEC3B807BC8BA5 , NATIVE_F1DDC4ED350BB2B5 , RUST_F1DDC4ED350BB2B5 , REFERENCE_F1DDC4ED350BB2B5 , NATIVE_185FCFDB5194C031 , RUST_185FCFDB5194C031 , REFERENCE_185FCFDB5194C031 , NATIVE_4DBF4CB928FD4866 , RUST_4DBF4CB928FD4866 , REFERENCE_4DBF4CB928FD4866] , } , } ,);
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
