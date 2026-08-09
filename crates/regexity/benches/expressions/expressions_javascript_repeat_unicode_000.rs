//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_000";
regexity::regex!(Native0, "(\\[([^\\]]+)\\])", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\[([^\\]]+)\\])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(Did you mean .+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(Did you mean .+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(%\\w+%)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(%\\w+%)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "('\\w+' option has not been set)",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "('\\w+' option has not been set)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(<script[^>]*>)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(<script[^>]*>)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(https?:\\/\\/\\S+)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(https?:\\/\\/\\S+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(Used? .+ instead)", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(Used? .+ instead)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\s+)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\s+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([?&][^=&#]*=)[^&#]*", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([?&][^=&#]*=)[^&#]*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.*Chrome\\/)(.*?)( .*)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.*Chrome\\/)(.*?)( .*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(.*Version\\/)(.*?)( .*)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(.*Version\\/)(.*?)( .*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(.*packages\\/.*\\/)(build)(\\/.*)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(.*packages\\/.*\\/)(build)(\\/.*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(\\w ) +", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(\\w ) +", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(\\.[^.]+?):", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(\\.[^.]+?):", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(,name=\\$\\d+)(,description=\\$\\d+),exact=true",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(,name=\\$\\d+)(,description=\\$\\d+),exact=true",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(<style[^>]+>)([\\S\\s]*?)(<\\/style>)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(<style[^>]+>)([\\S\\s]*?)(<\\/style>)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(<h3[^>]*>.*?<\\/h3>)\\n\\[source\\]\\(([^)]+)\\) \\[npm package\\]\\(([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(<h3[^>]*>.*?<\\/h3>)\\n\\[source\\]\\(([^)]+)\\) \\[npm package\\]\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(<svelte:options\\s.*?\\s?)accessors\\s?",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(<svelte:options\\s.*?\\s?)accessors\\s?",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "([?&])_=[^&]*", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "([?&])_=[^&]*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(.+?)[\\\\/](.+)", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(.+?)[\\\\/](.+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(.+?)\\.(.+)", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(.+?)\\.(.+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "([\\d+.e-]+)([a-z]*)", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "([\\d+.e-]+)([a-z]*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(\\d+)\\s+(\\d+)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(\\d+)\\s+(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "([\\w$-]+)(,)?", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "([\\w$-]+)(,)?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\w+)(\\])?(\\[|\\.)?", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\w+)(\\])?(\\[|\\.)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(\\w+)\\.\\.(\\w+)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(\\w+)\\.\\.(\\w+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(\\d+)_(\\d+)", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(\\d+)_(\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "([ \\t]*)<body[^>]*>", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "([ \\t]*)<body[^>]*>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "([ \\t]*)<head[^>]*>", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "([ \\t]*)<head[^>]*>", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "([ \\t]*)<html[^>]*>", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "([ \\t]*)<html[^>]*>", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "([^\\r\\n]*)\\r?\\n", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "([^\\r\\n]*)\\r?\\n", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(\\s*):(\\s*)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(\\s*):(\\s*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2678usize,
        id: "28e74e789bd6d6db",
        pattern: "(\\[([^\\]]+)\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/.github/scripts/announce.mjs",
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
        index: 1915usize,
        id: "35b26d939a4ab65a",
        pattern: "(Did you mean .+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 522usize,
        id: "e4e1342443eb2402",
        pattern: "(%\\w+%)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/process-messages/index.js",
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
        index: 533usize,
        id: "f1887e0cb782e038",
        pattern: "('\\w+' option has not been set)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 813usize,
        id: "e0228686bc8d8bbd",
        pattern: "(<script[^>]*>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 3079usize,
        id: "e974be73f89506b4",
        pattern: "(https?:\\/\\/\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm/sources/npmHttpUtils.ts",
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
        index: 2222usize,
        id: "0ce25c7ec4739c87",
        pattern: "(Used? .+ instead)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 2833usize,
        id: "7170d18cc7c4e49a",
        pattern: "(\\s+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-at-apply.ts",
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
        index: 2354usize,
        id: "b3eaca2e27988d4f",
        pattern: "([?&][^=&#]*=)[^&#]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/buildFullPath.js",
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
        index: 691usize,
        id: "60da762c765b85c4",
        pattern: "(.*Chrome\\/)(.*?)( .*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 693usize,
        id: "ae0b9f6fa350a664",
        pattern: "(.*Version\\/)(.*?)( .*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 695usize,
        id: "8b3941cb9986f34c",
        pattern: "(.*packages\\/.*\\/)(build)(\\/.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/mapCoverage.mjs",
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
        index: 2846usize,
        id: "dd7ec3a90262e0d4",
        pattern: "(\\w ) +",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 2623usize,
        id: "6c18a016202eac24",
        pattern: "(\\.[^.]+?):",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rollupLicensePlugin.ts",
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
        index: 615usize,
        id: "bde47fcd2cf3f17e",
        pattern: "(,name=\\$\\d+)(,description=\\$\\d+),exact=true",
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
        index: 816usize,
        id: "2bd7b3b7e28af5ab",
        pattern: "(<style[^>]+>)([\\S\\s]*?)(<\\/style>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 797usize,
        id: "e65350d9113cb6d4",
        pattern: "(<h3[^>]*>.*?<\\/h3>)\\n\\[source\\]\\(([^)]+)\\) \\[npm package\\]\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/main/build-site.js",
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
        index: 817usize,
        id: "244d365d02c2074f",
        pattern: "(<svelte:options\\s.*?\\s?)accessors\\s?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 2353usize,
        id: "234eac73af5c0753",
        pattern: "([?&])_=[^&]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 723usize,
        id: "94e3448f20feb1c7",
        pattern: "(.+?)[\\\\/](.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 725usize,
        id: "0e48514a2c19c6c0",
        pattern: "(.+?)\\.(.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/plugin-legacy/src/index.ts",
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
        index: 2409usize,
        id: "ee65d9b340f71699",
        pattern: "([\\d+.e-]+)([a-z]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/massage-ast/index.js",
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
        index: 2753usize,
        id: "674ba747d20170a1",
        pattern: "(\\d+)\\s+(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/cli-engine/formatters/stylish.js",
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
        index: 2439usize,
        id: "aa2587010569b631",
        pattern: "([\\w$-]+)(,)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/extract_svelte_ignore.js",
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
        index: 2854usize,
        id: "cd73c2ae45006da8",
        pattern: "(\\w+)(\\])?(\\[|\\.)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLUniforms.js",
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
        index: 2863usize,
        id: "71d317960040de07",
        pattern: "(\\w+)\\.\\.(\\w+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-patch/sources/tools/parse.ts",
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
        index: 2757usize,
        id: "d75ace4c7b355200",
        pattern: "(\\d+)_(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utilities.ts",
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
        index: 2275usize,
        id: "68708315096f2bba",
        pattern: "([ \\t]*)<body[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 2276usize,
        id: "747a6ce33c57921c",
        pattern: "([ \\t]*)<head[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 2277usize,
        id: "90f94d05c49744a7",
        pattern: "([ \\t]*)<html[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 2522usize,
        id: "6ac61754539d0561",
        pattern: "([^\\r\\n]*)\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 2828usize,
        id: "0f74b0d3d0620d45",
        pattern: "(\\s*):(\\s*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/key-spacing.js",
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
    fn setup_rust_28e74e789bd6d6db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28E74E789BD6D6DB,
        GROUP_NAME,
        "count_rust_pattern_28e74e789bd6d6db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28e74e789bd6d6db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28e74e789bd6d6db)]
    fn rust_28e74e789bd6d6db(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28e74e789bd6d6db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28e74e789bd6d6db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28E74E789BD6D6DB,
        GROUP_NAME,
        "count_rust_pattern_28e74e789bd6d6db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28e74e789bd6d6db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28e74e789bd6d6db)]
    fn reference_28e74e789bd6d6db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28e74e789bd6d6db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35b26d939a4ab65a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35B26D939A4AB65A,
        GROUP_NAME,
        "count_javascript_did_you_mean_35b26d939a4ab65a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::space_run(args = (8usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::alternating(args = (10usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35b26d939a4ab65a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35b26d939a4ab65a)]
    fn native_35b26d939a4ab65a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35b26d939a4ab65a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35b26d939a4ab65a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35B26D939A4AB65A,
        GROUP_NAME,
        "count_rust_did_you_mean_35b26d939a4ab65a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35b26d939a4ab65a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35b26d939a4ab65a)]
    fn rust_35b26d939a4ab65a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35b26d939a4ab65a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35b26d939a4ab65a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35B26D939A4AB65A,
        GROUP_NAME,
        "count_rust_did_you_mean_35b26d939a4ab65a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35b26d939a4ab65a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35b26d939a4ab65a)]
    fn reference_35b26d939a4ab65a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35b26d939a4ab65a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4e1342443eb2402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4E1342443EB2402,
        GROUP_NAME,
        "count_javascript_w_e4e1342443eb2402"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4e1342443eb2402)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4e1342443eb2402)]
    fn native_e4e1342443eb2402(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4e1342443eb2402"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4e1342443eb2402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4E1342443EB2402, GROUP_NAME, "count_rust_w_e4e1342443eb2402")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4e1342443eb2402)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4e1342443eb2402)]
    fn rust_e4e1342443eb2402(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4e1342443eb2402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4e1342443eb2402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4E1342443EB2402,
        GROUP_NAME,
        "count_rust_w_e4e1342443eb2402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4e1342443eb2402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4e1342443eb2402)]
    fn reference_e4e1342443eb2402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4e1342443eb2402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1887e0cb782e038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1887E0CB782E038,
        GROUP_NAME,
        "count_javascript_w_option_has_not_f1887e0cb782e038"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1887e0cb782e038)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1887e0cb782e038)]
    fn native_f1887e0cb782e038(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1887e0cb782e038"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1887e0cb782e038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1887E0CB782E038,
        GROUP_NAME,
        "count_rust_w_option_has_not_f1887e0cb782e038"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1887e0cb782e038)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1887e0cb782e038)]
    fn rust_f1887e0cb782e038(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1887e0cb782e038"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1887e0cb782e038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1887E0CB782E038,
        GROUP_NAME,
        "count_rust_w_option_has_not_f1887e0cb782e038"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1887e0cb782e038)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1887e0cb782e038)]
    fn reference_f1887e0cb782e038(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1887e0cb782e038"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0228686bc8d8bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0228686BC8D8BBD,
        GROUP_NAME,
        "count_rust_script_e0228686bc8d8bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0228686bc8d8bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0228686bc8d8bbd)]
    fn rust_e0228686bc8d8bbd(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0228686bc8d8bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0228686bc8d8bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0228686BC8D8BBD,
        GROUP_NAME,
        "count_rust_script_e0228686bc8d8bbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0228686bc8d8bbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0228686bc8d8bbd)]
    fn reference_e0228686bc8d8bbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0228686bc8d8bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e974be73f89506b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E974BE73F89506B4,
        GROUP_NAME,
        "count_javascript_https_s_e974be73f89506b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e974be73f89506b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e974be73f89506b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e974be73f89506b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e974be73f89506b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e974be73f89506b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e974be73f89506b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e974be73f89506b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e974be73f89506b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e974be73f89506b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e974be73f89506b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e974be73f89506b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e974be73f89506b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e974be73f89506b4)]
    fn native_e974be73f89506b4(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e974be73f89506b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e974be73f89506b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E974BE73F89506B4,
        GROUP_NAME,
        "count_rust_https_s_e974be73f89506b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e974be73f89506b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e974be73f89506b4)]
    fn rust_e974be73f89506b4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e974be73f89506b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e974be73f89506b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E974BE73F89506B4,
        GROUP_NAME,
        "count_rust_https_s_e974be73f89506b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e974be73f89506b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e974be73f89506b4)]
    fn reference_e974be73f89506b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e974be73f89506b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ce25c7ec4739c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CE25C7EC4739C87,
        GROUP_NAME,
        "count_javascript_used_instead_0ce25c7ec4739c87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ce25c7ec4739c87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ce25c7ec4739c87)]
    fn native_0ce25c7ec4739c87(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ce25c7ec4739c87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ce25c7ec4739c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CE25C7EC4739C87,
        GROUP_NAME,
        "count_rust_used_instead_0ce25c7ec4739c87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ce25c7ec4739c87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ce25c7ec4739c87)]
    fn rust_0ce25c7ec4739c87(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ce25c7ec4739c87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ce25c7ec4739c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CE25C7EC4739C87,
        GROUP_NAME,
        "count_rust_used_instead_0ce25c7ec4739c87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ce25c7ec4739c87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ce25c7ec4739c87)]
    fn reference_0ce25c7ec4739c87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ce25c7ec4739c87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7170d18cc7c4e49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7170D18CC7C4E49A,
        GROUP_NAME,
        "count_javascript_s_7170d18cc7c4e49a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7170d18cc7c4e49a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7170d18cc7c4e49a)]
    fn native_7170d18cc7c4e49a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7170d18cc7c4e49a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7170d18cc7c4e49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7170D18CC7C4E49A, GROUP_NAME, "count_rust_s_7170d18cc7c4e49a")]
    #[bench::empty(args = (0usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7170d18cc7c4e49a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7170d18cc7c4e49a)]
    fn rust_7170d18cc7c4e49a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7170d18cc7c4e49a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7170d18cc7c4e49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7170D18CC7C4E49A,
        GROUP_NAME,
        "count_rust_s_7170d18cc7c4e49a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7170d18cc7c4e49a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7170d18cc7c4e49a)]
    fn reference_7170d18cc7c4e49a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7170d18cc7c4e49a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3eaca2e27988d4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3EACA2E27988D4F,
        GROUP_NAME,
        "count_rust_pattern_b3eaca2e27988d4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3eaca2e27988d4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3eaca2e27988d4f)]
    fn rust_b3eaca2e27988d4f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3eaca2e27988d4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3eaca2e27988d4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3EACA2E27988D4F,
        GROUP_NAME,
        "count_rust_pattern_b3eaca2e27988d4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3eaca2e27988d4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3eaca2e27988d4f)]
    fn reference_b3eaca2e27988d4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3eaca2e27988d4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60da762c765b85c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60DA762C765B85C4,
        GROUP_NAME,
        "count_javascript_chrome_60da762c765b85c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60da762c765b85c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60da762c765b85c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60da762c765b85c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60da762c765b85c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60da762c765b85c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60da762c765b85c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60da762c765b85c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60da762c765b85c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_60da762c765b85c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60da762c765b85c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_60da762c765b85c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60da762c765b85c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60da762c765b85c4)]
    fn native_60da762c765b85c4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60da762c765b85c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60da762c765b85c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60DA762C765B85C4,
        GROUP_NAME,
        "count_rust_chrome_60da762c765b85c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60da762c765b85c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60da762c765b85c4)]
    fn rust_60da762c765b85c4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60da762c765b85c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60da762c765b85c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60DA762C765B85C4,
        GROUP_NAME,
        "count_rust_chrome_60da762c765b85c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60da762c765b85c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60da762c765b85c4)]
    fn reference_60da762c765b85c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60da762c765b85c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae0b9f6fa350a664(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE0B9F6FA350A664,
        GROUP_NAME,
        "count_javascript_version_ae0b9f6fa350a664"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae0b9f6fa350a664)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae0b9f6fa350a664)]
    fn native_ae0b9f6fa350a664(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae0b9f6fa350a664"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae0b9f6fa350a664(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE0B9F6FA350A664,
        GROUP_NAME,
        "count_rust_version_ae0b9f6fa350a664"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae0b9f6fa350a664)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae0b9f6fa350a664)]
    fn rust_ae0b9f6fa350a664(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae0b9f6fa350a664"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae0b9f6fa350a664(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE0B9F6FA350A664,
        GROUP_NAME,
        "count_rust_version_ae0b9f6fa350a664"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae0b9f6fa350a664)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae0b9f6fa350a664)]
    fn reference_ae0b9f6fa350a664(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae0b9f6fa350a664"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b3941cb9986f34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B3941CB9986F34C,
        GROUP_NAME,
        "count_javascript_packages_build_8b3941cb9986f34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b3941cb9986f34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b3941cb9986f34c)]
    fn native_8b3941cb9986f34c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b3941cb9986f34c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b3941cb9986f34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B3941CB9986F34C,
        GROUP_NAME,
        "count_rust_packages_build_8b3941cb9986f34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b3941cb9986f34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b3941cb9986f34c)]
    fn rust_8b3941cb9986f34c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b3941cb9986f34c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b3941cb9986f34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B3941CB9986F34C,
        GROUP_NAME,
        "count_rust_packages_build_8b3941cb9986f34c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b3941cb9986f34c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b3941cb9986f34c)]
    fn reference_8b3941cb9986f34c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b3941cb9986f34c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd7ec3a90262e0d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD7EC3A90262E0D4,
        GROUP_NAME,
        "count_javascript_w_dd7ec3a90262e0d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd7ec3a90262e0d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd7ec3a90262e0d4)]
    fn native_dd7ec3a90262e0d4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd7ec3a90262e0d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd7ec3a90262e0d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DD7EC3A90262E0D4, GROUP_NAME, "count_rust_w_dd7ec3a90262e0d4")]
    #[bench::empty(args = (0usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd7ec3a90262e0d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd7ec3a90262e0d4)]
    fn rust_dd7ec3a90262e0d4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd7ec3a90262e0d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd7ec3a90262e0d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD7EC3A90262E0D4,
        GROUP_NAME,
        "count_rust_w_dd7ec3a90262e0d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd7ec3a90262e0d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd7ec3a90262e0d4)]
    fn reference_dd7ec3a90262e0d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd7ec3a90262e0d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c18a016202eac24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C18A016202EAC24,
        GROUP_NAME,
        "count_rust_pattern_6c18a016202eac24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c18a016202eac24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c18a016202eac24)]
    fn rust_6c18a016202eac24(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c18a016202eac24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c18a016202eac24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C18A016202EAC24,
        GROUP_NAME,
        "count_rust_pattern_6c18a016202eac24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c18a016202eac24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c18a016202eac24)]
    fn reference_6c18a016202eac24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c18a016202eac24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bde47fcd2cf3f17e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDE47FCD2CF3F17E,
        GROUP_NAME,
        "count_javascript_name_d_description_d_bde47fcd2cf3f17e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bde47fcd2cf3f17e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bde47fcd2cf3f17e)]
    fn native_bde47fcd2cf3f17e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bde47fcd2cf3f17e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bde47fcd2cf3f17e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDE47FCD2CF3F17E,
        GROUP_NAME,
        "count_rust_name_d_description_d_bde47fcd2cf3f17e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bde47fcd2cf3f17e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bde47fcd2cf3f17e)]
    fn rust_bde47fcd2cf3f17e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bde47fcd2cf3f17e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bde47fcd2cf3f17e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDE47FCD2CF3F17E,
        GROUP_NAME,
        "count_rust_name_d_description_d_bde47fcd2cf3f17e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bde47fcd2cf3f17e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bde47fcd2cf3f17e)]
    fn reference_bde47fcd2cf3f17e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bde47fcd2cf3f17e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bd7b3b7e28af5ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BD7B3B7E28AF5AB,
        GROUP_NAME,
        "count_rust_style_s_s_style_2bd7b3b7e28af5ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bd7b3b7e28af5ab)]
    fn rust_2bd7b3b7e28af5ab(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bd7b3b7e28af5ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bd7b3b7e28af5ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BD7B3B7E28AF5AB,
        GROUP_NAME,
        "count_rust_style_s_s_style_2bd7b3b7e28af5ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bd7b3b7e28af5ab)]
    fn reference_2bd7b3b7e28af5ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bd7b3b7e28af5ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e65350d9113cb6d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E65350D9113CB6D4,
        GROUP_NAME,
        "count_javascript_h3_h3_n_source_e65350d9113cb6d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e65350d9113cb6d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e65350d9113cb6d4)]
    fn native_e65350d9113cb6d4(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e65350d9113cb6d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e65350d9113cb6d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E65350D9113CB6D4,
        GROUP_NAME,
        "count_rust_h3_h3_n_source_e65350d9113cb6d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e65350d9113cb6d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e65350d9113cb6d4)]
    fn rust_e65350d9113cb6d4(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e65350d9113cb6d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e65350d9113cb6d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E65350D9113CB6D4,
        GROUP_NAME,
        "count_rust_h3_h3_n_source_e65350d9113cb6d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e65350d9113cb6d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e65350d9113cb6d4)]
    fn reference_e65350d9113cb6d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e65350d9113cb6d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_244d365d02c2074f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_244D365D02C2074F,
        GROUP_NAME,
        "count_javascript_svelte_options_s_s_244d365d02c2074f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_244d365d02c2074f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_244d365d02c2074f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_244d365d02c2074f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_244d365d02c2074f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_244d365d02c2074f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_244d365d02c2074f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_244d365d02c2074f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_244d365d02c2074f)]
    #[bench::space_run(args = (8usize), setup = setup_native_244d365d02c2074f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_244d365d02c2074f)]
    #[bench::alternating(args = (10usize), setup = setup_native_244d365d02c2074f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_244d365d02c2074f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_244d365d02c2074f)]
    fn native_244d365d02c2074f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_244d365d02c2074f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_244d365d02c2074f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_244D365D02C2074F,
        GROUP_NAME,
        "count_rust_svelte_options_s_s_244d365d02c2074f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_244d365d02c2074f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_244d365d02c2074f)]
    fn rust_244d365d02c2074f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_244d365d02c2074f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_244d365d02c2074f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_244D365D02C2074F,
        GROUP_NAME,
        "count_rust_svelte_options_s_s_244d365d02c2074f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_244d365d02c2074f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_244d365d02c2074f)]
    fn reference_244d365d02c2074f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_244d365d02c2074f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_234eac73af5c0753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_234EAC73AF5C0753,
        GROUP_NAME,
        "count_rust_pattern_234eac73af5c0753"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::space_run(args = (8usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::alternating(args = (10usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_234eac73af5c0753)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_234eac73af5c0753)]
    fn rust_234eac73af5c0753(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_234eac73af5c0753"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_234eac73af5c0753(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_234EAC73AF5C0753,
        GROUP_NAME,
        "count_rust_pattern_234eac73af5c0753"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_234eac73af5c0753)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_234eac73af5c0753)]
    fn reference_234eac73af5c0753(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_234eac73af5c0753"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94e3448f20feb1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94E3448F20FEB1C7,
        GROUP_NAME,
        "count_javascript_pattern_94e3448f20feb1c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94e3448f20feb1c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94e3448f20feb1c7)]
    fn native_94e3448f20feb1c7(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94e3448f20feb1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94e3448f20feb1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94E3448F20FEB1C7,
        GROUP_NAME,
        "count_rust_pattern_94e3448f20feb1c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94e3448f20feb1c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94e3448f20feb1c7)]
    fn rust_94e3448f20feb1c7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94e3448f20feb1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94e3448f20feb1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94E3448F20FEB1C7,
        GROUP_NAME,
        "count_rust_pattern_94e3448f20feb1c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94e3448f20feb1c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94e3448f20feb1c7)]
    fn reference_94e3448f20feb1c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94e3448f20feb1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e48514a2c19c6c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E48514A2C19C6C0,
        GROUP_NAME,
        "count_javascript_pattern_0e48514a2c19c6c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e48514a2c19c6c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e48514a2c19c6c0)]
    fn native_0e48514a2c19c6c0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e48514a2c19c6c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e48514a2c19c6c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E48514A2C19C6C0,
        GROUP_NAME,
        "count_rust_pattern_0e48514a2c19c6c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e48514a2c19c6c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e48514a2c19c6c0)]
    fn rust_0e48514a2c19c6c0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e48514a2c19c6c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e48514a2c19c6c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E48514A2C19C6C0,
        GROUP_NAME,
        "count_rust_pattern_0e48514a2c19c6c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e48514a2c19c6c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e48514a2c19c6c0)]
    fn reference_0e48514a2c19c6c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e48514a2c19c6c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee65d9b340f71699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE65D9B340F71699,
        GROUP_NAME,
        "count_javascript_d_e_a_z_ee65d9b340f71699"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee65d9b340f71699)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee65d9b340f71699)]
    fn native_ee65d9b340f71699(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee65d9b340f71699"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee65d9b340f71699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE65D9B340F71699,
        GROUP_NAME,
        "count_rust_d_e_a_z_ee65d9b340f71699"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee65d9b340f71699)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee65d9b340f71699)]
    fn rust_ee65d9b340f71699(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee65d9b340f71699"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee65d9b340f71699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE65D9B340F71699,
        GROUP_NAME,
        "count_rust_d_e_a_z_ee65d9b340f71699"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee65d9b340f71699)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee65d9b340f71699)]
    fn reference_ee65d9b340f71699(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee65d9b340f71699"
        );
        std::hint::black_box(result)
    }
    fn setup_native_674ba747d20170a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_674BA747D20170A1,
        GROUP_NAME,
        "count_javascript_d_s_d_674ba747d20170a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_674ba747d20170a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_674ba747d20170a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_674ba747d20170a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_674ba747d20170a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_674ba747d20170a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_674ba747d20170a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_674ba747d20170a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_674ba747d20170a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_674ba747d20170a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_674ba747d20170a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_674ba747d20170a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_674ba747d20170a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_674ba747d20170a1)]
    fn native_674ba747d20170a1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_674ba747d20170a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_674ba747d20170a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_674BA747D20170A1, GROUP_NAME, "count_rust_d_s_d_674ba747d20170a1")]
    #[bench::empty(args = (0usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_674ba747d20170a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_674ba747d20170a1)]
    fn rust_674ba747d20170a1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_674ba747d20170a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_674ba747d20170a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_674BA747D20170A1,
        GROUP_NAME,
        "count_rust_d_s_d_674ba747d20170a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_674ba747d20170a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_674ba747d20170a1)]
    fn reference_674ba747d20170a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_674ba747d20170a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa2587010569b631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA2587010569B631,
        GROUP_NAME,
        "count_javascript_w_aa2587010569b631"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa2587010569b631)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa2587010569b631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa2587010569b631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa2587010569b631)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa2587010569b631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa2587010569b631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa2587010569b631)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa2587010569b631)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa2587010569b631)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa2587010569b631)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa2587010569b631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa2587010569b631)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa2587010569b631)]
    fn native_aa2587010569b631(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa2587010569b631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa2587010569b631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA2587010569B631, GROUP_NAME, "count_rust_w_aa2587010569b631")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa2587010569b631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa2587010569b631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa2587010569b631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa2587010569b631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa2587010569b631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa2587010569b631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa2587010569b631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa2587010569b631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa2587010569b631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa2587010569b631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa2587010569b631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa2587010569b631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa2587010569b631)]
    fn rust_aa2587010569b631(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa2587010569b631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa2587010569b631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA2587010569B631,
        GROUP_NAME,
        "count_rust_w_aa2587010569b631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa2587010569b631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa2587010569b631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa2587010569b631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa2587010569b631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa2587010569b631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa2587010569b631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa2587010569b631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa2587010569b631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa2587010569b631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa2587010569b631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa2587010569b631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa2587010569b631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa2587010569b631)]
    fn reference_aa2587010569b631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa2587010569b631"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd73c2ae45006da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD73C2AE45006DA8,
        GROUP_NAME,
        "count_javascript_w_cd73c2ae45006da8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd73c2ae45006da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd73c2ae45006da8)]
    fn native_cd73c2ae45006da8(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd73c2ae45006da8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd73c2ae45006da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CD73C2AE45006DA8, GROUP_NAME, "count_rust_w_cd73c2ae45006da8")]
    #[bench::empty(args = (0usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd73c2ae45006da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd73c2ae45006da8)]
    fn rust_cd73c2ae45006da8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd73c2ae45006da8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd73c2ae45006da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD73C2AE45006DA8,
        GROUP_NAME,
        "count_rust_w_cd73c2ae45006da8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd73c2ae45006da8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd73c2ae45006da8)]
    fn reference_cd73c2ae45006da8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd73c2ae45006da8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71d317960040de07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71D317960040DE07,
        GROUP_NAME,
        "count_javascript_w_w_71d317960040de07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71d317960040de07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71d317960040de07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71d317960040de07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71d317960040de07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71d317960040de07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71d317960040de07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71d317960040de07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71d317960040de07)]
    #[bench::space_run(args = (8usize), setup = setup_native_71d317960040de07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71d317960040de07)]
    #[bench::alternating(args = (10usize), setup = setup_native_71d317960040de07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71d317960040de07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71d317960040de07)]
    fn native_71d317960040de07(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71d317960040de07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71d317960040de07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_71D317960040DE07, GROUP_NAME, "count_rust_w_w_71d317960040de07")]
    #[bench::empty(args = (0usize), setup = setup_rust_71d317960040de07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71d317960040de07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71d317960040de07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71d317960040de07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71d317960040de07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71d317960040de07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71d317960040de07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71d317960040de07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71d317960040de07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71d317960040de07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71d317960040de07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71d317960040de07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71d317960040de07)]
    fn rust_71d317960040de07(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71d317960040de07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71d317960040de07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71D317960040DE07,
        GROUP_NAME,
        "count_rust_w_w_71d317960040de07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71d317960040de07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71d317960040de07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71d317960040de07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71d317960040de07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71d317960040de07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71d317960040de07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71d317960040de07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71d317960040de07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71d317960040de07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71d317960040de07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71d317960040de07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71d317960040de07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71d317960040de07)]
    fn reference_71d317960040de07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71d317960040de07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d75ace4c7b355200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D75ACE4C7B355200,
        GROUP_NAME,
        "count_javascript_d_d_d75ace4c7b355200"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::space_run(args = (8usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::alternating(args = (10usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d75ace4c7b355200)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d75ace4c7b355200)]
    fn native_d75ace4c7b355200(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d75ace4c7b355200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d75ace4c7b355200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D75ACE4C7B355200, GROUP_NAME, "count_rust_d_d_d75ace4c7b355200")]
    #[bench::empty(args = (0usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d75ace4c7b355200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d75ace4c7b355200)]
    fn rust_d75ace4c7b355200(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d75ace4c7b355200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d75ace4c7b355200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D75ACE4C7B355200,
        GROUP_NAME,
        "count_rust_d_d_d75ace4c7b355200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d75ace4c7b355200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d75ace4c7b355200)]
    fn reference_d75ace4c7b355200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d75ace4c7b355200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68708315096f2bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68708315096F2BBA,
        GROUP_NAME,
        "count_rust_t_body_68708315096f2bba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68708315096f2bba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68708315096f2bba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68708315096f2bba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68708315096f2bba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68708315096f2bba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68708315096f2bba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68708315096f2bba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68708315096f2bba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68708315096f2bba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68708315096f2bba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68708315096f2bba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68708315096f2bba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68708315096f2bba)]
    fn rust_68708315096f2bba(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68708315096f2bba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68708315096f2bba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68708315096F2BBA,
        GROUP_NAME,
        "count_rust_t_body_68708315096f2bba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68708315096f2bba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68708315096f2bba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68708315096f2bba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68708315096f2bba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68708315096f2bba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68708315096f2bba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68708315096f2bba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68708315096f2bba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68708315096f2bba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68708315096f2bba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68708315096f2bba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68708315096f2bba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68708315096f2bba)]
    fn reference_68708315096f2bba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68708315096f2bba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_747a6ce33c57921c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_747A6CE33C57921C,
        GROUP_NAME,
        "count_rust_t_head_747a6ce33c57921c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_747a6ce33c57921c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_747a6ce33c57921c)]
    fn rust_747a6ce33c57921c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_747a6ce33c57921c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_747a6ce33c57921c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_747A6CE33C57921C,
        GROUP_NAME,
        "count_rust_t_head_747a6ce33c57921c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_747a6ce33c57921c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_747a6ce33c57921c)]
    fn reference_747a6ce33c57921c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_747a6ce33c57921c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90f94d05c49744a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90F94D05C49744A7,
        GROUP_NAME,
        "count_rust_t_html_90f94d05c49744a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90f94d05c49744a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90f94d05c49744a7)]
    fn rust_90f94d05c49744a7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90f94d05c49744a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90f94d05c49744a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90F94D05C49744A7,
        GROUP_NAME,
        "count_rust_t_html_90f94d05c49744a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90f94d05c49744a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90f94d05c49744a7)]
    fn reference_90f94d05c49744a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90f94d05c49744a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ac61754539d0561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AC61754539D0561,
        GROUP_NAME,
        "count_rust_r_n_r_n_6ac61754539d0561"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ac61754539d0561)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ac61754539d0561)]
    fn rust_6ac61754539d0561(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ac61754539d0561"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ac61754539d0561(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AC61754539D0561,
        GROUP_NAME,
        "count_rust_r_n_r_n_6ac61754539d0561"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ac61754539d0561)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ac61754539d0561)]
    fn reference_6ac61754539d0561(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ac61754539d0561"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f74b0d3d0620d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F74B0D3D0620D45,
        GROUP_NAME,
        "count_javascript_s_s_0f74b0d3d0620d45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f74b0d3d0620d45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f74b0d3d0620d45)]
    fn native_0f74b0d3d0620d45(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f74b0d3d0620d45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f74b0d3d0620d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0F74B0D3D0620D45, GROUP_NAME, "count_rust_s_s_0f74b0d3d0620d45")]
    #[bench::empty(args = (0usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f74b0d3d0620d45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f74b0d3d0620d45)]
    fn rust_0f74b0d3d0620d45(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f74b0d3d0620d45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f74b0d3d0620d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F74B0D3D0620D45,
        GROUP_NAME,
        "count_rust_s_s_0f74b0d3d0620d45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f74b0d3d0620d45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f74b0d3d0620d45)]
    fn reference_0f74b0d3d0620d45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f74b0d3d0620d45"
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
                criterion::BenchmarkId::new(RUST_28E74E789BD6D6DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28e74e789bd6d6db(regime);
                    bencher.iter(|| rust_28e74e789bd6d6db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28E74E789BD6D6DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28e74e789bd6d6db(regime);
                    bencher.iter(|| reference_28e74e789bd6d6db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35B26D939A4AB65A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35b26d939a4ab65a(regime);
                    bencher.iter(|| native_35b26d939a4ab65a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35B26D939A4AB65A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35b26d939a4ab65a(regime);
                    bencher.iter(|| rust_35b26d939a4ab65a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35B26D939A4AB65A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35b26d939a4ab65a(regime);
                    bencher.iter(|| reference_35b26d939a4ab65a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4E1342443EB2402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4e1342443eb2402(regime);
                    bencher.iter(|| native_e4e1342443eb2402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4E1342443EB2402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4e1342443eb2402(regime);
                    bencher.iter(|| rust_e4e1342443eb2402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4E1342443EB2402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4e1342443eb2402(regime);
                    bencher.iter(|| reference_e4e1342443eb2402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1887E0CB782E038.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1887e0cb782e038(regime);
                    bencher.iter(|| native_f1887e0cb782e038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1887E0CB782E038.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1887e0cb782e038(regime);
                    bencher.iter(|| rust_f1887e0cb782e038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1887E0CB782E038.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1887e0cb782e038(regime);
                    bencher.iter(|| reference_f1887e0cb782e038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0228686BC8D8BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0228686bc8d8bbd(regime);
                    bencher.iter(|| rust_e0228686bc8d8bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0228686BC8D8BBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0228686bc8d8bbd(regime);
                    bencher.iter(|| reference_e0228686bc8d8bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E974BE73F89506B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e974be73f89506b4(regime);
                    bencher.iter(|| native_e974be73f89506b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E974BE73F89506B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e974be73f89506b4(regime);
                    bencher.iter(|| rust_e974be73f89506b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E974BE73F89506B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e974be73f89506b4(regime);
                    bencher.iter(|| reference_e974be73f89506b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CE25C7EC4739C87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ce25c7ec4739c87(regime);
                    bencher.iter(|| native_0ce25c7ec4739c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CE25C7EC4739C87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ce25c7ec4739c87(regime);
                    bencher.iter(|| rust_0ce25c7ec4739c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CE25C7EC4739C87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ce25c7ec4739c87(regime);
                    bencher.iter(|| reference_0ce25c7ec4739c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7170D18CC7C4E49A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7170d18cc7c4e49a(regime);
                    bencher.iter(|| native_7170d18cc7c4e49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7170D18CC7C4E49A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7170d18cc7c4e49a(regime);
                    bencher.iter(|| rust_7170d18cc7c4e49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7170D18CC7C4E49A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7170d18cc7c4e49a(regime);
                    bencher.iter(|| reference_7170d18cc7c4e49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3EACA2E27988D4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3eaca2e27988d4f(regime);
                    bencher.iter(|| rust_b3eaca2e27988d4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3EACA2E27988D4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3eaca2e27988d4f(regime);
                    bencher.iter(|| reference_b3eaca2e27988d4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60DA762C765B85C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60da762c765b85c4(regime);
                    bencher.iter(|| native_60da762c765b85c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60DA762C765B85C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60da762c765b85c4(regime);
                    bencher.iter(|| rust_60da762c765b85c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60DA762C765B85C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60da762c765b85c4(regime);
                    bencher.iter(|| reference_60da762c765b85c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE0B9F6FA350A664.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae0b9f6fa350a664(regime);
                    bencher.iter(|| native_ae0b9f6fa350a664(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE0B9F6FA350A664.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae0b9f6fa350a664(regime);
                    bencher.iter(|| rust_ae0b9f6fa350a664(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE0B9F6FA350A664.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae0b9f6fa350a664(regime);
                    bencher.iter(|| reference_ae0b9f6fa350a664(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B3941CB9986F34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b3941cb9986f34c(regime);
                    bencher.iter(|| native_8b3941cb9986f34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B3941CB9986F34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b3941cb9986f34c(regime);
                    bencher.iter(|| rust_8b3941cb9986f34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B3941CB9986F34C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b3941cb9986f34c(regime);
                    bencher.iter(|| reference_8b3941cb9986f34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD7EC3A90262E0D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd7ec3a90262e0d4(regime);
                    bencher.iter(|| native_dd7ec3a90262e0d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD7EC3A90262E0D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd7ec3a90262e0d4(regime);
                    bencher.iter(|| rust_dd7ec3a90262e0d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD7EC3A90262E0D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd7ec3a90262e0d4(regime);
                    bencher.iter(|| reference_dd7ec3a90262e0d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C18A016202EAC24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c18a016202eac24(regime);
                    bencher.iter(|| rust_6c18a016202eac24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C18A016202EAC24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c18a016202eac24(regime);
                    bencher.iter(|| reference_6c18a016202eac24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDE47FCD2CF3F17E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bde47fcd2cf3f17e(regime);
                    bencher.iter(|| native_bde47fcd2cf3f17e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDE47FCD2CF3F17E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bde47fcd2cf3f17e(regime);
                    bencher.iter(|| rust_bde47fcd2cf3f17e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDE47FCD2CF3F17E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bde47fcd2cf3f17e(regime);
                    bencher.iter(|| reference_bde47fcd2cf3f17e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BD7B3B7E28AF5AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bd7b3b7e28af5ab(regime);
                    bencher.iter(|| rust_2bd7b3b7e28af5ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BD7B3B7E28AF5AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bd7b3b7e28af5ab(regime);
                    bencher.iter(|| reference_2bd7b3b7e28af5ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E65350D9113CB6D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e65350d9113cb6d4(regime);
                    bencher.iter(|| native_e65350d9113cb6d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E65350D9113CB6D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e65350d9113cb6d4(regime);
                    bencher.iter(|| rust_e65350d9113cb6d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E65350D9113CB6D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e65350d9113cb6d4(regime);
                    bencher.iter(|| reference_e65350d9113cb6d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_244D365D02C2074F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_244d365d02c2074f(regime);
                    bencher.iter(|| native_244d365d02c2074f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_244D365D02C2074F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_244d365d02c2074f(regime);
                    bencher.iter(|| rust_244d365d02c2074f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_244D365D02C2074F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_244d365d02c2074f(regime);
                    bencher.iter(|| reference_244d365d02c2074f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_234EAC73AF5C0753.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_234eac73af5c0753(regime);
                    bencher.iter(|| rust_234eac73af5c0753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_234EAC73AF5C0753.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_234eac73af5c0753(regime);
                    bencher.iter(|| reference_234eac73af5c0753(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94E3448F20FEB1C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94e3448f20feb1c7(regime);
                    bencher.iter(|| native_94e3448f20feb1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94E3448F20FEB1C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94e3448f20feb1c7(regime);
                    bencher.iter(|| rust_94e3448f20feb1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94E3448F20FEB1C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94e3448f20feb1c7(regime);
                    bencher.iter(|| reference_94e3448f20feb1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E48514A2C19C6C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e48514a2c19c6c0(regime);
                    bencher.iter(|| native_0e48514a2c19c6c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E48514A2C19C6C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e48514a2c19c6c0(regime);
                    bencher.iter(|| rust_0e48514a2c19c6c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E48514A2C19C6C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e48514a2c19c6c0(regime);
                    bencher.iter(|| reference_0e48514a2c19c6c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE65D9B340F71699.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee65d9b340f71699(regime);
                    bencher.iter(|| native_ee65d9b340f71699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE65D9B340F71699.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee65d9b340f71699(regime);
                    bencher.iter(|| rust_ee65d9b340f71699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE65D9B340F71699.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee65d9b340f71699(regime);
                    bencher.iter(|| reference_ee65d9b340f71699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_674BA747D20170A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_674ba747d20170a1(regime);
                    bencher.iter(|| native_674ba747d20170a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_674BA747D20170A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_674ba747d20170a1(regime);
                    bencher.iter(|| rust_674ba747d20170a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_674BA747D20170A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_674ba747d20170a1(regime);
                    bencher.iter(|| reference_674ba747d20170a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA2587010569B631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa2587010569b631(regime);
                    bencher.iter(|| native_aa2587010569b631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA2587010569B631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa2587010569b631(regime);
                    bencher.iter(|| rust_aa2587010569b631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA2587010569B631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa2587010569b631(regime);
                    bencher.iter(|| reference_aa2587010569b631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD73C2AE45006DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd73c2ae45006da8(regime);
                    bencher.iter(|| native_cd73c2ae45006da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD73C2AE45006DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd73c2ae45006da8(regime);
                    bencher.iter(|| rust_cd73c2ae45006da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD73C2AE45006DA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd73c2ae45006da8(regime);
                    bencher.iter(|| reference_cd73c2ae45006da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71D317960040DE07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71d317960040de07(regime);
                    bencher.iter(|| native_71d317960040de07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71D317960040DE07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71d317960040de07(regime);
                    bencher.iter(|| rust_71d317960040de07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71D317960040DE07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71d317960040de07(regime);
                    bencher.iter(|| reference_71d317960040de07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D75ACE4C7B355200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d75ace4c7b355200(regime);
                    bencher.iter(|| native_d75ace4c7b355200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D75ACE4C7B355200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d75ace4c7b355200(regime);
                    bencher.iter(|| rust_d75ace4c7b355200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D75ACE4C7B355200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d75ace4c7b355200(regime);
                    bencher.iter(|| reference_d75ace4c7b355200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68708315096F2BBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68708315096f2bba(regime);
                    bencher.iter(|| rust_68708315096f2bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68708315096F2BBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68708315096f2bba(regime);
                    bencher.iter(|| reference_68708315096f2bba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_747A6CE33C57921C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_747a6ce33c57921c(regime);
                    bencher.iter(|| rust_747a6ce33c57921c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_747A6CE33C57921C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_747a6ce33c57921c(regime);
                    bencher.iter(|| reference_747a6ce33c57921c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90F94D05C49744A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90f94d05c49744a7(regime);
                    bencher.iter(|| rust_90f94d05c49744a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90F94D05C49744A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90f94d05c49744a7(regime);
                    bencher.iter(|| reference_90f94d05c49744a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AC61754539D0561.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ac61754539d0561(regime);
                    bencher.iter(|| rust_6ac61754539d0561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AC61754539D0561.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ac61754539d0561(regime);
                    bencher.iter(|| reference_6ac61754539d0561(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F74B0D3D0620D45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f74b0d3d0620d45(regime);
                    bencher.iter(|| native_0f74b0d3d0620d45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F74B0D3D0620D45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f74b0d3d0620d45(regime);
                    bencher.iter(|| rust_0f74b0d3d0620d45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F74B0D3D0620D45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f74b0d3d0620d45(regime);
                    bencher.iter(|| reference_0f74b0d3d0620d45(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_28E74E789BD6D6DB , REFERENCE_28E74E789BD6D6DB , NATIVE_35B26D939A4AB65A , RUST_35B26D939A4AB65A , REFERENCE_35B26D939A4AB65A , NATIVE_E4E1342443EB2402 , RUST_E4E1342443EB2402 , REFERENCE_E4E1342443EB2402 , NATIVE_F1887E0CB782E038 , RUST_F1887E0CB782E038 , REFERENCE_F1887E0CB782E038 , RUST_E0228686BC8D8BBD , REFERENCE_E0228686BC8D8BBD , NATIVE_E974BE73F89506B4 , RUST_E974BE73F89506B4 , REFERENCE_E974BE73F89506B4 , NATIVE_0CE25C7EC4739C87 , RUST_0CE25C7EC4739C87 , REFERENCE_0CE25C7EC4739C87 , NATIVE_7170D18CC7C4E49A , RUST_7170D18CC7C4E49A , REFERENCE_7170D18CC7C4E49A , RUST_B3EACA2E27988D4F , REFERENCE_B3EACA2E27988D4F , NATIVE_60DA762C765B85C4 , RUST_60DA762C765B85C4 , REFERENCE_60DA762C765B85C4 , NATIVE_AE0B9F6FA350A664 , RUST_AE0B9F6FA350A664 , REFERENCE_AE0B9F6FA350A664 , NATIVE_8B3941CB9986F34C , RUST_8B3941CB9986F34C , REFERENCE_8B3941CB9986F34C , NATIVE_DD7EC3A90262E0D4 , RUST_DD7EC3A90262E0D4 , REFERENCE_DD7EC3A90262E0D4 , RUST_6C18A016202EAC24 , REFERENCE_6C18A016202EAC24 , NATIVE_BDE47FCD2CF3F17E , RUST_BDE47FCD2CF3F17E , REFERENCE_BDE47FCD2CF3F17E , RUST_2BD7B3B7E28AF5AB , REFERENCE_2BD7B3B7E28AF5AB , NATIVE_E65350D9113CB6D4 , RUST_E65350D9113CB6D4 , REFERENCE_E65350D9113CB6D4 , NATIVE_244D365D02C2074F , RUST_244D365D02C2074F , REFERENCE_244D365D02C2074F , RUST_234EAC73AF5C0753 , REFERENCE_234EAC73AF5C0753 , NATIVE_94E3448F20FEB1C7 , RUST_94E3448F20FEB1C7 , REFERENCE_94E3448F20FEB1C7 , NATIVE_0E48514A2C19C6C0 , RUST_0E48514A2C19C6C0 , REFERENCE_0E48514A2C19C6C0 , NATIVE_EE65D9B340F71699 , RUST_EE65D9B340F71699 , REFERENCE_EE65D9B340F71699 , NATIVE_674BA747D20170A1 , RUST_674BA747D20170A1 , REFERENCE_674BA747D20170A1 , NATIVE_AA2587010569B631 , RUST_AA2587010569B631 , REFERENCE_AA2587010569B631 , NATIVE_CD73C2AE45006DA8 , RUST_CD73C2AE45006DA8 , REFERENCE_CD73C2AE45006DA8 , NATIVE_71D317960040DE07 , RUST_71D317960040DE07 , REFERENCE_71D317960040DE07 , NATIVE_D75ACE4C7B355200 , RUST_D75ACE4C7B355200 , REFERENCE_D75ACE4C7B355200 , RUST_68708315096F2BBA , REFERENCE_68708315096F2BBA , RUST_747A6CE33C57921C , REFERENCE_747A6CE33C57921C , RUST_90F94D05C49744A7 , REFERENCE_90F94D05C49744A7 , RUST_6AC61754539D0561 , REFERENCE_6AC61754539D0561 , NATIVE_0F74B0D3D0620D45 , RUST_0F74B0D3D0620D45 , REFERENCE_0F74B0D3D0620D45] , } , } ,);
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
