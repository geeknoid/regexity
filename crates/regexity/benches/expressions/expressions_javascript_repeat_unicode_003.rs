//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_003";
regexity::regex!(Native0, "\\s\\s*", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\s\\s*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "[\\s;{]\\*[a-zA-Z-][\\w-]+\\s*:",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[\\s;{]\\*[a-zA-Z-][\\w-]+\\s*:", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[\\u001B\\u009B]\\[\\d{1,2}m",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[\\u001B\\u009B]\\[\\d{1,2}m", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\((\\d+-\\d+)\\)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\((\\d+-\\d+)\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "## \\[(\\d+\\.\\d+\\.\\d+)\\]",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "## \\[(\\d+\\.\\d+\\.\\d+)\\]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "__VITE_INLINE_CSS__([a-z\\d]{8}_\\d+)__",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "__VITE_INLINE_CSS__([a-z\\d]{8}_\\d+)__",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\/(GHSA-[\\w-]+)", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\/(GHSA-[\\w-]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\/(src\\/.+)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\/(src\\/.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "Playwright listening on (ws:\\/\\/\\S+)",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "Playwright listening on (ws:\\/\\/\\S+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\]\\((\\/[^)]+)\\)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\]\\((\\/[^)]+)\\)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "open (https?:\\/\\/\\S+)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "open (https?:\\/\\/\\S+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Cannot find module '(.+?)' loaded from (.+)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "Cannot find module '(.+?)' loaded from (.+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\$\\.get\\((.+?)\\)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\$\\.get\\((.+?)\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<%=([\\s\\S]+?)%>", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<%=([\\s\\S]+?)%>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "%(\\S+?)%", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "%(\\S+?)%", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "<%([\\s\\S]+?)%>", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<%([\\s\\S]+?)%>", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\{\\{(.+?)\\}\\}", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\{\\{(.+?)\\}\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\*(.+?)\\*", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\*(.+?)\\*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<%-([\\s\\S]+?)%>", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<%-([\\s\\S]+?)%>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "defineProps<([\\s\\S]+?)>\\s?\\(\\)",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "defineProps<([\\s\\S]+?)>\\s?\\(\\)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " tab=([\\w\\d-]+)", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " tab=([\\w\\d-]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, ":(\\d+)", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ":(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, " lang=([\\w\\d]+)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, " lang=([\\w\\d]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "ERROR: 0:(\\d+)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "ERROR: 0:(\\d+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "get_by_([\\w]+)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "get_by_([\\w]+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "&index=(\\d+)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "&index=(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "Executable doesn't exist at ([^\\r\\n]+)",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "Executable doesn't exist at ([^\\r\\n]+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "__vite_buildTimeImportMetaUrl_(\\d+)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "__vite_buildTimeImportMetaUrl_(\\d+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "firefox\\/(\\d+)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "firefox\\/(\\d+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Dashboard is running pid=(\\d+)",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Dashboard is running pid=(\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\$(\\d+)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\$(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "withastro\\/astro\\/packages\\/integrations\\/([\\w-]+)",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "withastro\\/astro\\/packages\\/integrations\\/([\\w-]+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8342usize,
        id: "a89fe84d0865bae5",
        pattern: "\\s\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/roleUtils.ts",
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
        index: 5734usize,
        id: "3b5396e84a0edc3f",
        pattern: "[\\s;{]\\*[a-zA-Z-][\\w-]+\\s*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 5774usize,
        id: "60552890fe5b4538",
        pattern: "[\\u001B\\u009B]\\[\\d{1,2}m",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-reporters/src/wrapAnsiString.ts",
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
        index: 6399usize,
        id: "611c3184d38d2ea0",
        pattern: "\\((\\d+-\\d+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/build_daily_comment.mjs",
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
        index: 306usize,
        id: "0a8498ba36dd4331",
        pattern: "## \\[(\\d+\\.\\d+\\.\\d+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/merge-changelogs.ts",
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
        index: 13005usize,
        id: "ad64028e8bb3b0e2",
        pattern: "__VITE_INLINE_CSS__([a-z\\d]{8}_\\d+)__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 6801usize,
        id: "086d85721f29259c",
        pattern: "\\/(GHSA-[\\w-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/audit/src/index.ts",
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
        index: 6806usize,
        id: "0897898cae6d932b",
        pattern: "\\/(src\\/.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/sync/index.ts",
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
        index: 5081usize,
        id: "93a9d8cff603a34d",
        pattern: "Playwright listening on (ws:\\/\\/\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/webkit/webkit.ts",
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
        index: 7558usize,
        id: "7ba40228efc28337",
        pattern: "\\]\\((\\/[^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/generate-types.js",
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
        index: 13603usize,
        id: "32e19b29f32351a6",
        pattern: "open (https?:\\/\\/\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm/sources/npmHttpUtils.ts",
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
        index: 4759usize,
        id: "530d4b73ede885a9",
        pattern: "Cannot find module '(.+?)' loaded from (.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/netlify/src/lib/nft.ts",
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
        index: 6297usize,
        id: "1d915dab757cf363",
        pattern: "\\$\\.get\\((.+?)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/internal/client/reactivity/async.js",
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
        index: 4231usize,
        id: "37cf40d0bf24c3e7",
        pattern: "<%=([\\s\\S]+?)%>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 369usize,
        id: "47ccfc61d976d1ed",
        pattern: "%(\\S+?)%",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 4229usize,
        id: "67bb0658957dc95c",
        pattern: "<%([\\s\\S]+?)%>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 8505usize,
        id: "8c1b1a91ddb5c76c",
        pattern: "\\{\\{(.+?)\\}\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed/angular-interpolation.js",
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
        index: 6557usize,
        id: "a938ed803b55f6a8",
        pattern: "\\*(.+?)\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-config/src/Deprecated.ts",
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
        index: 4230usize,
        id: "d015f1a2447d44d7",
        pattern: "<%-([\\s\\S]+?)%>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 13200usize,
        id: "c26c87bb144522b2",
        pattern: "defineProps<([\\s\\S]+?)>\\s?\\(\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/vue/src/editor.cts",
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
        index: 245usize,
        id: "0e7405209f1b1d7b",
        pattern: " tab=([\\w\\d-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 3717usize,
        id: "168b05244345fd77",
        pattern: ":(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/vscode-zipfs/sources/TerminalLinkProvider.ts",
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
        index: 237usize,
        id: "16dbf0eb8268e105",
        pattern: " lang=([\\w\\d]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 4816usize,
        id: "2d2c99071540747b",
        pattern: "ERROR: 0:(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl-fallback/WebGLBackend.js",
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
        index: 13313usize,
        id: "36a63a9b0c7a3765",
        pattern: "get_by_([\\w]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 459usize,
        id: "36e46be3574ee466",
        pattern: "&index=(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 4829usize,
        id: "3db32ec8f9047b53",
        pattern: "Executable doesn't exist at ([^\\r\\n]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/mcp/browserFactory.ts",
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
        index: 13020usize,
        id: "3f76a151b5281be3",
        pattern: "__vite_buildTimeImportMetaUrl_(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
        index: 13290usize,
        id: "44b7d32adf493c89",
        pattern: "firefox\\/(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io/client-dist/socket.io.js",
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
        index: 4799usize,
        id: "47d16f62c6242ff6",
        pattern: "Dashboard is running pid=(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/program.ts",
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
        index: 6259usize,
        id: "4fe9669fb47c0e17",
        pattern: "\\$(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 13914usize,
        id: "60c88b17d1417245",
        pattern: "withastro\\/astro\\/packages\\/integrations\\/([\\w-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
    fn setup_native_a89fe84d0865bae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A89FE84D0865BAE5,
        GROUP_NAME,
        "count_javascript_s_s_a89fe84d0865bae5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a89fe84d0865bae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a89fe84d0865bae5)]
    fn native_a89fe84d0865bae5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a89fe84d0865bae5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a89fe84d0865bae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A89FE84D0865BAE5, GROUP_NAME, "count_rust_s_s_a89fe84d0865bae5")]
    #[bench::empty(args = (0usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a89fe84d0865bae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a89fe84d0865bae5)]
    fn rust_a89fe84d0865bae5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a89fe84d0865bae5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a89fe84d0865bae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A89FE84D0865BAE5,
        GROUP_NAME,
        "count_rust_s_s_a89fe84d0865bae5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a89fe84d0865bae5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a89fe84d0865bae5)]
    fn reference_a89fe84d0865bae5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a89fe84d0865bae5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b5396e84a0edc3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B5396E84A0EDC3F,
        GROUP_NAME,
        "count_javascript_s_a_za_z_3b5396e84a0edc3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b5396e84a0edc3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b5396e84a0edc3f)]
    fn native_3b5396e84a0edc3f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b5396e84a0edc3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b5396e84a0edc3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B5396E84A0EDC3F,
        GROUP_NAME,
        "count_rust_s_a_za_z_3b5396e84a0edc3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b5396e84a0edc3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b5396e84a0edc3f)]
    fn rust_3b5396e84a0edc3f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b5396e84a0edc3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b5396e84a0edc3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B5396E84A0EDC3F,
        GROUP_NAME,
        "count_rust_s_a_za_z_3b5396e84a0edc3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b5396e84a0edc3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b5396e84a0edc3f)]
    fn reference_3b5396e84a0edc3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b5396e84a0edc3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60552890fe5b4538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60552890FE5B4538,
        GROUP_NAME,
        "count_javascript_u001b_u009b_d_1_60552890fe5b4538"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60552890fe5b4538)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60552890fe5b4538)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60552890fe5b4538)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60552890fe5b4538)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60552890fe5b4538)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60552890fe5b4538)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60552890fe5b4538)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60552890fe5b4538)]
    #[bench::space_run(args = (8usize), setup = setup_native_60552890fe5b4538)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60552890fe5b4538)]
    #[bench::alternating(args = (10usize), setup = setup_native_60552890fe5b4538)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60552890fe5b4538)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60552890fe5b4538)]
    fn native_60552890fe5b4538(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60552890fe5b4538"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60552890fe5b4538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60552890FE5B4538,
        GROUP_NAME,
        "count_rust_u001b_u009b_d_1_60552890fe5b4538"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60552890fe5b4538)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60552890fe5b4538)]
    fn rust_60552890fe5b4538(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60552890fe5b4538"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60552890fe5b4538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60552890FE5B4538,
        GROUP_NAME,
        "count_rust_u001b_u009b_d_1_60552890fe5b4538"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60552890fe5b4538)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60552890fe5b4538)]
    fn reference_60552890fe5b4538(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60552890fe5b4538"
        );
        std::hint::black_box(result)
    }
    fn setup_native_611c3184d38d2ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_611C3184D38D2EA0,
        GROUP_NAME,
        "count_javascript_d_d_611c3184d38d2ea0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::space_run(args = (8usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::alternating(args = (10usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_611c3184d38d2ea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_611c3184d38d2ea0)]
    fn native_611c3184d38d2ea0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_611c3184d38d2ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_611c3184d38d2ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_611C3184D38D2EA0, GROUP_NAME, "count_rust_d_d_611c3184d38d2ea0")]
    #[bench::empty(args = (0usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_611c3184d38d2ea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_611c3184d38d2ea0)]
    fn rust_611c3184d38d2ea0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_611c3184d38d2ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_611c3184d38d2ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_611C3184D38D2EA0,
        GROUP_NAME,
        "count_rust_d_d_611c3184d38d2ea0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_611c3184d38d2ea0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_611c3184d38d2ea0)]
    fn reference_611c3184d38d2ea0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_611c3184d38d2ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a8498ba36dd4331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A8498BA36DD4331,
        GROUP_NAME,
        "count_javascript_d_d_d_0a8498ba36dd4331"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a8498ba36dd4331)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a8498ba36dd4331)]
    fn native_0a8498ba36dd4331(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a8498ba36dd4331"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a8498ba36dd4331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0A8498BA36DD4331, GROUP_NAME, "count_rust_d_d_d_0a8498ba36dd4331")]
    #[bench::empty(args = (0usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a8498ba36dd4331)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a8498ba36dd4331)]
    fn rust_0a8498ba36dd4331(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a8498ba36dd4331"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a8498ba36dd4331(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A8498BA36DD4331,
        GROUP_NAME,
        "count_rust_d_d_d_0a8498ba36dd4331"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a8498ba36dd4331)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a8498ba36dd4331)]
    fn reference_0a8498ba36dd4331(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a8498ba36dd4331"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad64028e8bb3b0e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD64028E8BB3B0E2,
        GROUP_NAME,
        "count_javascript_vite_inline_css_a_ad64028e8bb3b0e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad64028e8bb3b0e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad64028e8bb3b0e2)]
    fn native_ad64028e8bb3b0e2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad64028e8bb3b0e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad64028e8bb3b0e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD64028E8BB3B0E2,
        GROUP_NAME,
        "count_rust_vite_inline_css_a_ad64028e8bb3b0e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad64028e8bb3b0e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad64028e8bb3b0e2)]
    fn rust_ad64028e8bb3b0e2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad64028e8bb3b0e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad64028e8bb3b0e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD64028E8BB3B0E2,
        GROUP_NAME,
        "count_rust_vite_inline_css_a_ad64028e8bb3b0e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad64028e8bb3b0e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad64028e8bb3b0e2)]
    fn reference_ad64028e8bb3b0e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad64028e8bb3b0e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_086d85721f29259c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_086D85721F29259C,
        GROUP_NAME,
        "count_javascript_ghsa_w_086d85721f29259c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_086d85721f29259c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_086d85721f29259c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_086d85721f29259c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_086d85721f29259c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_086d85721f29259c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_086d85721f29259c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_086d85721f29259c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_086d85721f29259c)]
    #[bench::space_run(args = (8usize), setup = setup_native_086d85721f29259c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_086d85721f29259c)]
    #[bench::alternating(args = (10usize), setup = setup_native_086d85721f29259c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_086d85721f29259c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_086d85721f29259c)]
    fn native_086d85721f29259c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_086d85721f29259c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_086d85721f29259c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_086D85721F29259C,
        GROUP_NAME,
        "count_rust_ghsa_w_086d85721f29259c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_086d85721f29259c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_086d85721f29259c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_086d85721f29259c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_086d85721f29259c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_086d85721f29259c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_086d85721f29259c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_086d85721f29259c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_086d85721f29259c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_086d85721f29259c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_086d85721f29259c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_086d85721f29259c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_086d85721f29259c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_086d85721f29259c)]
    fn rust_086d85721f29259c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_086d85721f29259c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_086d85721f29259c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_086D85721F29259C,
        GROUP_NAME,
        "count_rust_ghsa_w_086d85721f29259c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_086d85721f29259c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_086d85721f29259c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_086d85721f29259c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_086d85721f29259c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_086d85721f29259c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_086d85721f29259c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_086d85721f29259c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_086d85721f29259c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_086d85721f29259c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_086d85721f29259c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_086d85721f29259c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_086d85721f29259c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_086d85721f29259c)]
    fn reference_086d85721f29259c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_086d85721f29259c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0897898cae6d932b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0897898CAE6D932B,
        GROUP_NAME,
        "count_javascript_src_0897898cae6d932b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0897898cae6d932b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0897898cae6d932b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0897898cae6d932b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0897898cae6d932b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0897898cae6d932b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0897898cae6d932b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0897898cae6d932b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0897898cae6d932b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0897898cae6d932b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0897898cae6d932b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0897898cae6d932b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0897898cae6d932b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0897898cae6d932b)]
    fn native_0897898cae6d932b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0897898cae6d932b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0897898cae6d932b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0897898CAE6D932B, GROUP_NAME, "count_rust_src_0897898cae6d932b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0897898cae6d932b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0897898cae6d932b)]
    fn rust_0897898cae6d932b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0897898cae6d932b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0897898cae6d932b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0897898CAE6D932B,
        GROUP_NAME,
        "count_rust_src_0897898cae6d932b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0897898cae6d932b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0897898cae6d932b)]
    fn reference_0897898cae6d932b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0897898cae6d932b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93a9d8cff603a34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93A9D8CFF603A34D,
        GROUP_NAME,
        "count_javascript_playwright_listening_on_ws_93a9d8cff603a34d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::space_run(args = (8usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::alternating(args = (10usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93a9d8cff603a34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93a9d8cff603a34d)]
    fn native_93a9d8cff603a34d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93a9d8cff603a34d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93a9d8cff603a34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93A9D8CFF603A34D,
        GROUP_NAME,
        "count_rust_playwright_listening_on_ws_93a9d8cff603a34d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93a9d8cff603a34d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93a9d8cff603a34d)]
    fn rust_93a9d8cff603a34d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93a9d8cff603a34d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93a9d8cff603a34d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93A9D8CFF603A34D,
        GROUP_NAME,
        "count_rust_playwright_listening_on_ws_93a9d8cff603a34d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93a9d8cff603a34d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93a9d8cff603a34d)]
    fn reference_93a9d8cff603a34d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93a9d8cff603a34d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ba40228efc28337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BA40228EFC28337,
        GROUP_NAME,
        "count_rust_pattern_7ba40228efc28337"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ba40228efc28337)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ba40228efc28337)]
    fn rust_7ba40228efc28337(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ba40228efc28337"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ba40228efc28337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BA40228EFC28337,
        GROUP_NAME,
        "count_rust_pattern_7ba40228efc28337"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ba40228efc28337)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ba40228efc28337)]
    fn reference_7ba40228efc28337(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ba40228efc28337"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32e19b29f32351a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32E19B29F32351A6,
        GROUP_NAME,
        "count_javascript_open_https_s_32e19b29f32351a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32e19b29f32351a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32e19b29f32351a6)]
    fn native_32e19b29f32351a6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32e19b29f32351a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32e19b29f32351a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32E19B29F32351A6,
        GROUP_NAME,
        "count_rust_open_https_s_32e19b29f32351a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32e19b29f32351a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32e19b29f32351a6)]
    fn rust_32e19b29f32351a6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32e19b29f32351a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32e19b29f32351a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32E19B29F32351A6,
        GROUP_NAME,
        "count_rust_open_https_s_32e19b29f32351a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32e19b29f32351a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32e19b29f32351a6)]
    fn reference_32e19b29f32351a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32e19b29f32351a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_530d4b73ede885a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_530D4B73EDE885A9,
        GROUP_NAME,
        "count_javascript_cannot_find_module_loaded_530d4b73ede885a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_530d4b73ede885a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_530d4b73ede885a9)]
    fn native_530d4b73ede885a9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_530d4b73ede885a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_530d4b73ede885a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_530D4B73EDE885A9,
        GROUP_NAME,
        "count_rust_cannot_find_module_loaded_530d4b73ede885a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_530d4b73ede885a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_530d4b73ede885a9)]
    fn rust_530d4b73ede885a9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_530d4b73ede885a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_530d4b73ede885a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_530D4B73EDE885A9,
        GROUP_NAME,
        "count_rust_cannot_find_module_loaded_530d4b73ede885a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_530d4b73ede885a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_530d4b73ede885a9)]
    fn reference_530d4b73ede885a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_530d4b73ede885a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d915dab757cf363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D915DAB757CF363,
        GROUP_NAME,
        "count_javascript_get_1d915dab757cf363"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d915dab757cf363)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d915dab757cf363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d915dab757cf363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d915dab757cf363)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d915dab757cf363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d915dab757cf363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d915dab757cf363)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d915dab757cf363)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d915dab757cf363)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d915dab757cf363)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d915dab757cf363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d915dab757cf363)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d915dab757cf363)]
    fn native_1d915dab757cf363(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d915dab757cf363"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d915dab757cf363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D915DAB757CF363, GROUP_NAME, "count_rust_get_1d915dab757cf363")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d915dab757cf363)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d915dab757cf363)]
    fn rust_1d915dab757cf363(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d915dab757cf363"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d915dab757cf363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D915DAB757CF363,
        GROUP_NAME,
        "count_rust_get_1d915dab757cf363"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d915dab757cf363)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d915dab757cf363)]
    fn reference_1d915dab757cf363(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d915dab757cf363"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37cf40d0bf24c3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_37CF40D0BF24C3E7, GROUP_NAME, "count_rust_s_s_37cf40d0bf24c3e7")]
    #[bench::empty(args = (0usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37cf40d0bf24c3e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37cf40d0bf24c3e7)]
    fn rust_37cf40d0bf24c3e7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37cf40d0bf24c3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37cf40d0bf24c3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37CF40D0BF24C3E7,
        GROUP_NAME,
        "count_rust_s_s_37cf40d0bf24c3e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37cf40d0bf24c3e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37cf40d0bf24c3e7)]
    fn reference_37cf40d0bf24c3e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37cf40d0bf24c3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47ccfc61d976d1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47CCFC61D976D1ED,
        GROUP_NAME,
        "count_javascript_s_47ccfc61d976d1ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47ccfc61d976d1ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47ccfc61d976d1ed)]
    fn native_47ccfc61d976d1ed(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47ccfc61d976d1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47ccfc61d976d1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47CCFC61D976D1ED, GROUP_NAME, "count_rust_s_47ccfc61d976d1ed")]
    #[bench::empty(args = (0usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47ccfc61d976d1ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47ccfc61d976d1ed)]
    fn rust_47ccfc61d976d1ed(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47ccfc61d976d1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47ccfc61d976d1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47CCFC61D976D1ED,
        GROUP_NAME,
        "count_rust_s_47ccfc61d976d1ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47ccfc61d976d1ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47ccfc61d976d1ed)]
    fn reference_47ccfc61d976d1ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47ccfc61d976d1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67bb0658957dc95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_67BB0658957DC95C, GROUP_NAME, "count_rust_s_s_67bb0658957dc95c")]
    #[bench::empty(args = (0usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67bb0658957dc95c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67bb0658957dc95c)]
    fn rust_67bb0658957dc95c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67bb0658957dc95c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67bb0658957dc95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67BB0658957DC95C,
        GROUP_NAME,
        "count_rust_s_s_67bb0658957dc95c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67bb0658957dc95c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67bb0658957dc95c)]
    fn reference_67bb0658957dc95c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67bb0658957dc95c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c1b1a91ddb5c76c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C1B1A91DDB5C76C,
        GROUP_NAME,
        "count_javascript_pattern_8c1b1a91ddb5c76c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c1b1a91ddb5c76c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c1b1a91ddb5c76c)]
    fn native_8c1b1a91ddb5c76c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c1b1a91ddb5c76c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c1b1a91ddb5c76c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C1B1A91DDB5C76C,
        GROUP_NAME,
        "count_rust_pattern_8c1b1a91ddb5c76c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c1b1a91ddb5c76c)]
    fn rust_8c1b1a91ddb5c76c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c1b1a91ddb5c76c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c1b1a91ddb5c76c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C1B1A91DDB5C76C,
        GROUP_NAME,
        "count_rust_pattern_8c1b1a91ddb5c76c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c1b1a91ddb5c76c)]
    fn reference_8c1b1a91ddb5c76c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c1b1a91ddb5c76c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a938ed803b55f6a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A938ED803B55F6A8,
        GROUP_NAME,
        "count_javascript_pattern_a938ed803b55f6a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a938ed803b55f6a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a938ed803b55f6a8)]
    fn native_a938ed803b55f6a8(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a938ed803b55f6a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a938ed803b55f6a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A938ED803B55F6A8,
        GROUP_NAME,
        "count_rust_pattern_a938ed803b55f6a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a938ed803b55f6a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a938ed803b55f6a8)]
    fn rust_a938ed803b55f6a8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a938ed803b55f6a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a938ed803b55f6a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A938ED803B55F6A8,
        GROUP_NAME,
        "count_rust_pattern_a938ed803b55f6a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a938ed803b55f6a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a938ed803b55f6a8)]
    fn reference_a938ed803b55f6a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a938ed803b55f6a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d015f1a2447d44d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D015F1A2447D44D7, GROUP_NAME, "count_rust_s_s_d015f1a2447d44d7")]
    #[bench::empty(args = (0usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d015f1a2447d44d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d015f1a2447d44d7)]
    fn rust_d015f1a2447d44d7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d015f1a2447d44d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d015f1a2447d44d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D015F1A2447D44D7,
        GROUP_NAME,
        "count_rust_s_s_d015f1a2447d44d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d015f1a2447d44d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d015f1a2447d44d7)]
    fn reference_d015f1a2447d44d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d015f1a2447d44d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c26c87bb144522b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C26C87BB144522B2,
        GROUP_NAME,
        "count_javascript_defineprops_s_s_s_c26c87bb144522b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c26c87bb144522b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c26c87bb144522b2)]
    fn native_c26c87bb144522b2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c26c87bb144522b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c26c87bb144522b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C26C87BB144522B2,
        GROUP_NAME,
        "count_rust_defineprops_s_s_s_c26c87bb144522b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c26c87bb144522b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c26c87bb144522b2)]
    fn rust_c26c87bb144522b2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c26c87bb144522b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c26c87bb144522b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C26C87BB144522B2,
        GROUP_NAME,
        "count_rust_defineprops_s_s_s_c26c87bb144522b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c26c87bb144522b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c26c87bb144522b2)]
    fn reference_c26c87bb144522b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c26c87bb144522b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e7405209f1b1d7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E7405209F1B1D7B,
        GROUP_NAME,
        "count_javascript_tab_w_d_0e7405209f1b1d7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e7405209f1b1d7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e7405209f1b1d7b)]
    fn native_0e7405209f1b1d7b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e7405209f1b1d7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e7405209f1b1d7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E7405209F1B1D7B,
        GROUP_NAME,
        "count_rust_tab_w_d_0e7405209f1b1d7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e7405209f1b1d7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e7405209f1b1d7b)]
    fn rust_0e7405209f1b1d7b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e7405209f1b1d7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e7405209f1b1d7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E7405209F1B1D7B,
        GROUP_NAME,
        "count_rust_tab_w_d_0e7405209f1b1d7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e7405209f1b1d7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e7405209f1b1d7b)]
    fn reference_0e7405209f1b1d7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e7405209f1b1d7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_168b05244345fd77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_168B05244345FD77,
        GROUP_NAME,
        "count_javascript_d_168b05244345fd77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_168b05244345fd77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_168b05244345fd77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_168b05244345fd77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_168b05244345fd77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_168b05244345fd77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_168b05244345fd77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_168b05244345fd77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_168b05244345fd77)]
    #[bench::space_run(args = (8usize), setup = setup_native_168b05244345fd77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_168b05244345fd77)]
    #[bench::alternating(args = (10usize), setup = setup_native_168b05244345fd77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_168b05244345fd77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_168b05244345fd77)]
    fn native_168b05244345fd77(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_168b05244345fd77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_168b05244345fd77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_168B05244345FD77, GROUP_NAME, "count_rust_d_168b05244345fd77")]
    #[bench::empty(args = (0usize), setup = setup_rust_168b05244345fd77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_168b05244345fd77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_168b05244345fd77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_168b05244345fd77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_168b05244345fd77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_168b05244345fd77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_168b05244345fd77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_168b05244345fd77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_168b05244345fd77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_168b05244345fd77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_168b05244345fd77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_168b05244345fd77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_168b05244345fd77)]
    fn rust_168b05244345fd77(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_168b05244345fd77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_168b05244345fd77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_168B05244345FD77,
        GROUP_NAME,
        "count_rust_d_168b05244345fd77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_168b05244345fd77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_168b05244345fd77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_168b05244345fd77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_168b05244345fd77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_168b05244345fd77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_168b05244345fd77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_168b05244345fd77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_168b05244345fd77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_168b05244345fd77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_168b05244345fd77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_168b05244345fd77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_168b05244345fd77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_168b05244345fd77)]
    fn reference_168b05244345fd77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_168b05244345fd77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16dbf0eb8268e105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16DBF0EB8268E105,
        GROUP_NAME,
        "count_javascript_lang_w_d_16dbf0eb8268e105"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::space_run(args = (8usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::alternating(args = (10usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16dbf0eb8268e105)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16dbf0eb8268e105)]
    fn native_16dbf0eb8268e105(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16dbf0eb8268e105"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16dbf0eb8268e105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16DBF0EB8268E105,
        GROUP_NAME,
        "count_rust_lang_w_d_16dbf0eb8268e105"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16dbf0eb8268e105)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16dbf0eb8268e105)]
    fn rust_16dbf0eb8268e105(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16dbf0eb8268e105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16dbf0eb8268e105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16DBF0EB8268E105,
        GROUP_NAME,
        "count_rust_lang_w_d_16dbf0eb8268e105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16dbf0eb8268e105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16dbf0eb8268e105)]
    fn reference_16dbf0eb8268e105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16dbf0eb8268e105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d2c99071540747b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D2C99071540747B,
        GROUP_NAME,
        "count_javascript_error_0_d_2d2c99071540747b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d2c99071540747b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d2c99071540747b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d2c99071540747b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d2c99071540747b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d2c99071540747b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d2c99071540747b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d2c99071540747b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d2c99071540747b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d2c99071540747b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d2c99071540747b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d2c99071540747b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d2c99071540747b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d2c99071540747b)]
    fn native_2d2c99071540747b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d2c99071540747b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d2c99071540747b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D2C99071540747B,
        GROUP_NAME,
        "count_rust_error_0_d_2d2c99071540747b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d2c99071540747b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d2c99071540747b)]
    fn rust_2d2c99071540747b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d2c99071540747b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d2c99071540747b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D2C99071540747B,
        GROUP_NAME,
        "count_rust_error_0_d_2d2c99071540747b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d2c99071540747b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d2c99071540747b)]
    fn reference_2d2c99071540747b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d2c99071540747b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36a63a9b0c7a3765(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36A63A9B0C7A3765,
        GROUP_NAME,
        "count_javascript_get_by_w_36a63a9b0c7a3765"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::space_run(args = (8usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::alternating(args = (10usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36a63a9b0c7a3765)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36a63a9b0c7a3765)]
    fn native_36a63a9b0c7a3765(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36a63a9b0c7a3765"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36a63a9b0c7a3765(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36A63A9B0C7A3765,
        GROUP_NAME,
        "count_rust_get_by_w_36a63a9b0c7a3765"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36a63a9b0c7a3765)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36a63a9b0c7a3765)]
    fn rust_36a63a9b0c7a3765(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36a63a9b0c7a3765"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36a63a9b0c7a3765(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36A63A9B0C7A3765,
        GROUP_NAME,
        "count_rust_get_by_w_36a63a9b0c7a3765"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36a63a9b0c7a3765)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36a63a9b0c7a3765)]
    fn reference_36a63a9b0c7a3765(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36a63a9b0c7a3765"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36e46be3574ee466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36E46BE3574EE466,
        GROUP_NAME,
        "count_javascript_index_d_36e46be3574ee466"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36e46be3574ee466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36e46be3574ee466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36e46be3574ee466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36e46be3574ee466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36e46be3574ee466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36e46be3574ee466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36e46be3574ee466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36e46be3574ee466)]
    #[bench::space_run(args = (8usize), setup = setup_native_36e46be3574ee466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36e46be3574ee466)]
    #[bench::alternating(args = (10usize), setup = setup_native_36e46be3574ee466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36e46be3574ee466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36e46be3574ee466)]
    fn native_36e46be3574ee466(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36e46be3574ee466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36e46be3574ee466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36E46BE3574EE466,
        GROUP_NAME,
        "count_rust_index_d_36e46be3574ee466"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36e46be3574ee466)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36e46be3574ee466)]
    fn rust_36e46be3574ee466(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36e46be3574ee466"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36e46be3574ee466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36E46BE3574EE466,
        GROUP_NAME,
        "count_rust_index_d_36e46be3574ee466"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36e46be3574ee466)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36e46be3574ee466)]
    fn reference_36e46be3574ee466(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36e46be3574ee466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3db32ec8f9047b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DB32EC8F9047B53,
        GROUP_NAME,
        "count_rust_executable_doesn_t_exist_3db32ec8f9047b53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3db32ec8f9047b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3db32ec8f9047b53)]
    fn rust_3db32ec8f9047b53(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3db32ec8f9047b53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3db32ec8f9047b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DB32EC8F9047B53,
        GROUP_NAME,
        "count_rust_executable_doesn_t_exist_3db32ec8f9047b53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3db32ec8f9047b53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3db32ec8f9047b53)]
    fn reference_3db32ec8f9047b53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3db32ec8f9047b53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f76a151b5281be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F76A151B5281BE3,
        GROUP_NAME,
        "count_javascript_vite_buildtimeimportmetaurl_3f76a151b5281be3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f76a151b5281be3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f76a151b5281be3)]
    fn native_3f76a151b5281be3(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f76a151b5281be3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f76a151b5281be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F76A151B5281BE3,
        GROUP_NAME,
        "count_rust_vite_buildtimeimportmetaurl_3f76a151b5281be3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f76a151b5281be3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f76a151b5281be3)]
    fn rust_3f76a151b5281be3(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f76a151b5281be3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f76a151b5281be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F76A151B5281BE3,
        GROUP_NAME,
        "count_rust_vite_buildtimeimportmetaurl_3f76a151b5281be3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f76a151b5281be3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f76a151b5281be3)]
    fn reference_3f76a151b5281be3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f76a151b5281be3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44b7d32adf493c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44B7D32ADF493C89,
        GROUP_NAME,
        "count_javascript_firefox_d_44b7d32adf493c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::space_run(args = (8usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::alternating(args = (10usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44b7d32adf493c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44b7d32adf493c89)]
    fn native_44b7d32adf493c89(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44b7d32adf493c89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44b7d32adf493c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44B7D32ADF493C89,
        GROUP_NAME,
        "count_rust_firefox_d_44b7d32adf493c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44b7d32adf493c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44b7d32adf493c89)]
    fn rust_44b7d32adf493c89(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44b7d32adf493c89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44b7d32adf493c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44B7D32ADF493C89,
        GROUP_NAME,
        "count_rust_firefox_d_44b7d32adf493c89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44b7d32adf493c89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44b7d32adf493c89)]
    fn reference_44b7d32adf493c89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44b7d32adf493c89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47d16f62c6242ff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47D16F62C6242FF6,
        GROUP_NAME,
        "count_javascript_dashboard_is_running_pid_47d16f62c6242ff6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::space_run(args = (8usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::alternating(args = (10usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47d16f62c6242ff6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47d16f62c6242ff6)]
    fn native_47d16f62c6242ff6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47d16f62c6242ff6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47d16f62c6242ff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47D16F62C6242FF6,
        GROUP_NAME,
        "count_rust_dashboard_is_running_pid_47d16f62c6242ff6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47d16f62c6242ff6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47d16f62c6242ff6)]
    fn rust_47d16f62c6242ff6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47d16f62c6242ff6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47d16f62c6242ff6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47D16F62C6242FF6,
        GROUP_NAME,
        "count_rust_dashboard_is_running_pid_47d16f62c6242ff6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47d16f62c6242ff6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47d16f62c6242ff6)]
    fn reference_47d16f62c6242ff6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47d16f62c6242ff6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fe9669fb47c0e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FE9669FB47C0E17,
        GROUP_NAME,
        "count_javascript_d_4fe9669fb47c0e17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fe9669fb47c0e17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fe9669fb47c0e17)]
    fn native_4fe9669fb47c0e17(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fe9669fb47c0e17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fe9669fb47c0e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4FE9669FB47C0E17, GROUP_NAME, "count_rust_d_4fe9669fb47c0e17")]
    #[bench::empty(args = (0usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fe9669fb47c0e17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fe9669fb47c0e17)]
    fn rust_4fe9669fb47c0e17(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fe9669fb47c0e17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fe9669fb47c0e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FE9669FB47C0E17,
        GROUP_NAME,
        "count_rust_d_4fe9669fb47c0e17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fe9669fb47c0e17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fe9669fb47c0e17)]
    fn reference_4fe9669fb47c0e17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fe9669fb47c0e17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60c88b17d1417245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60C88B17D1417245,
        GROUP_NAME,
        "count_javascript_withastro_astro_packages_int_60c88b17d1417245"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60c88b17d1417245)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60c88b17d1417245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60c88b17d1417245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60c88b17d1417245)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60c88b17d1417245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60c88b17d1417245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60c88b17d1417245)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60c88b17d1417245)]
    #[bench::space_run(args = (8usize), setup = setup_native_60c88b17d1417245)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60c88b17d1417245)]
    #[bench::alternating(args = (10usize), setup = setup_native_60c88b17d1417245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60c88b17d1417245)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60c88b17d1417245)]
    fn native_60c88b17d1417245(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60c88b17d1417245"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60c88b17d1417245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60C88B17D1417245,
        GROUP_NAME,
        "count_rust_withastro_astro_packages_int_60c88b17d1417245"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60c88b17d1417245)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60c88b17d1417245)]
    fn rust_60c88b17d1417245(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60c88b17d1417245"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60c88b17d1417245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60C88B17D1417245,
        GROUP_NAME,
        "count_rust_withastro_astro_packages_int_60c88b17d1417245"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60c88b17d1417245)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60c88b17d1417245)]
    fn reference_60c88b17d1417245(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60c88b17d1417245"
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
                criterion::BenchmarkId::new(NATIVE_A89FE84D0865BAE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a89fe84d0865bae5(regime);
                    bencher.iter(|| native_a89fe84d0865bae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A89FE84D0865BAE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a89fe84d0865bae5(regime);
                    bencher.iter(|| rust_a89fe84d0865bae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A89FE84D0865BAE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a89fe84d0865bae5(regime);
                    bencher.iter(|| reference_a89fe84d0865bae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B5396E84A0EDC3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b5396e84a0edc3f(regime);
                    bencher.iter(|| native_3b5396e84a0edc3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B5396E84A0EDC3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b5396e84a0edc3f(regime);
                    bencher.iter(|| rust_3b5396e84a0edc3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B5396E84A0EDC3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b5396e84a0edc3f(regime);
                    bencher.iter(|| reference_3b5396e84a0edc3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60552890FE5B4538.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60552890fe5b4538(regime);
                    bencher.iter(|| native_60552890fe5b4538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60552890FE5B4538.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60552890fe5b4538(regime);
                    bencher.iter(|| rust_60552890fe5b4538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60552890FE5B4538.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60552890fe5b4538(regime);
                    bencher.iter(|| reference_60552890fe5b4538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_611C3184D38D2EA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_611c3184d38d2ea0(regime);
                    bencher.iter(|| native_611c3184d38d2ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_611C3184D38D2EA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_611c3184d38d2ea0(regime);
                    bencher.iter(|| rust_611c3184d38d2ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_611C3184D38D2EA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_611c3184d38d2ea0(regime);
                    bencher.iter(|| reference_611c3184d38d2ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A8498BA36DD4331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a8498ba36dd4331(regime);
                    bencher.iter(|| native_0a8498ba36dd4331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A8498BA36DD4331.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a8498ba36dd4331(regime);
                    bencher.iter(|| rust_0a8498ba36dd4331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A8498BA36DD4331.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a8498ba36dd4331(regime);
                    bencher.iter(|| reference_0a8498ba36dd4331(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD64028E8BB3B0E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad64028e8bb3b0e2(regime);
                    bencher.iter(|| native_ad64028e8bb3b0e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD64028E8BB3B0E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad64028e8bb3b0e2(regime);
                    bencher.iter(|| rust_ad64028e8bb3b0e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD64028E8BB3B0E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad64028e8bb3b0e2(regime);
                    bencher.iter(|| reference_ad64028e8bb3b0e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_086D85721F29259C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_086d85721f29259c(regime);
                    bencher.iter(|| native_086d85721f29259c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_086D85721F29259C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_086d85721f29259c(regime);
                    bencher.iter(|| rust_086d85721f29259c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_086D85721F29259C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_086d85721f29259c(regime);
                    bencher.iter(|| reference_086d85721f29259c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0897898CAE6D932B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0897898cae6d932b(regime);
                    bencher.iter(|| native_0897898cae6d932b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0897898CAE6D932B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0897898cae6d932b(regime);
                    bencher.iter(|| rust_0897898cae6d932b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0897898CAE6D932B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0897898cae6d932b(regime);
                    bencher.iter(|| reference_0897898cae6d932b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93A9D8CFF603A34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93a9d8cff603a34d(regime);
                    bencher.iter(|| native_93a9d8cff603a34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93A9D8CFF603A34D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93a9d8cff603a34d(regime);
                    bencher.iter(|| rust_93a9d8cff603a34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93A9D8CFF603A34D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93a9d8cff603a34d(regime);
                    bencher.iter(|| reference_93a9d8cff603a34d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BA40228EFC28337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ba40228efc28337(regime);
                    bencher.iter(|| rust_7ba40228efc28337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BA40228EFC28337.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ba40228efc28337(regime);
                    bencher.iter(|| reference_7ba40228efc28337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32E19B29F32351A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32e19b29f32351a6(regime);
                    bencher.iter(|| native_32e19b29f32351a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32E19B29F32351A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32e19b29f32351a6(regime);
                    bencher.iter(|| rust_32e19b29f32351a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32E19B29F32351A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32e19b29f32351a6(regime);
                    bencher.iter(|| reference_32e19b29f32351a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_530D4B73EDE885A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_530d4b73ede885a9(regime);
                    bencher.iter(|| native_530d4b73ede885a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_530D4B73EDE885A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_530d4b73ede885a9(regime);
                    bencher.iter(|| rust_530d4b73ede885a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_530D4B73EDE885A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_530d4b73ede885a9(regime);
                    bencher.iter(|| reference_530d4b73ede885a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D915DAB757CF363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d915dab757cf363(regime);
                    bencher.iter(|| native_1d915dab757cf363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D915DAB757CF363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d915dab757cf363(regime);
                    bencher.iter(|| rust_1d915dab757cf363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D915DAB757CF363.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d915dab757cf363(regime);
                    bencher.iter(|| reference_1d915dab757cf363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37CF40D0BF24C3E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37cf40d0bf24c3e7(regime);
                    bencher.iter(|| rust_37cf40d0bf24c3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37CF40D0BF24C3E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37cf40d0bf24c3e7(regime);
                    bencher.iter(|| reference_37cf40d0bf24c3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47CCFC61D976D1ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47ccfc61d976d1ed(regime);
                    bencher.iter(|| native_47ccfc61d976d1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47CCFC61D976D1ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47ccfc61d976d1ed(regime);
                    bencher.iter(|| rust_47ccfc61d976d1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47CCFC61D976D1ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47ccfc61d976d1ed(regime);
                    bencher.iter(|| reference_47ccfc61d976d1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67BB0658957DC95C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67bb0658957dc95c(regime);
                    bencher.iter(|| rust_67bb0658957dc95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67BB0658957DC95C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67bb0658957dc95c(regime);
                    bencher.iter(|| reference_67bb0658957dc95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C1B1A91DDB5C76C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c1b1a91ddb5c76c(regime);
                    bencher.iter(|| native_8c1b1a91ddb5c76c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C1B1A91DDB5C76C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c1b1a91ddb5c76c(regime);
                    bencher.iter(|| rust_8c1b1a91ddb5c76c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C1B1A91DDB5C76C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c1b1a91ddb5c76c(regime);
                    bencher.iter(|| reference_8c1b1a91ddb5c76c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A938ED803B55F6A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a938ed803b55f6a8(regime);
                    bencher.iter(|| native_a938ed803b55f6a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A938ED803B55F6A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a938ed803b55f6a8(regime);
                    bencher.iter(|| rust_a938ed803b55f6a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A938ED803B55F6A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a938ed803b55f6a8(regime);
                    bencher.iter(|| reference_a938ed803b55f6a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D015F1A2447D44D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d015f1a2447d44d7(regime);
                    bencher.iter(|| rust_d015f1a2447d44d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D015F1A2447D44D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d015f1a2447d44d7(regime);
                    bencher.iter(|| reference_d015f1a2447d44d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C26C87BB144522B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c26c87bb144522b2(regime);
                    bencher.iter(|| native_c26c87bb144522b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C26C87BB144522B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c26c87bb144522b2(regime);
                    bencher.iter(|| rust_c26c87bb144522b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C26C87BB144522B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c26c87bb144522b2(regime);
                    bencher.iter(|| reference_c26c87bb144522b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E7405209F1B1D7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e7405209f1b1d7b(regime);
                    bencher.iter(|| native_0e7405209f1b1d7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E7405209F1B1D7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e7405209f1b1d7b(regime);
                    bencher.iter(|| rust_0e7405209f1b1d7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E7405209F1B1D7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e7405209f1b1d7b(regime);
                    bencher.iter(|| reference_0e7405209f1b1d7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_168B05244345FD77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_168b05244345fd77(regime);
                    bencher.iter(|| native_168b05244345fd77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_168B05244345FD77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_168b05244345fd77(regime);
                    bencher.iter(|| rust_168b05244345fd77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_168B05244345FD77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_168b05244345fd77(regime);
                    bencher.iter(|| reference_168b05244345fd77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16DBF0EB8268E105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16dbf0eb8268e105(regime);
                    bencher.iter(|| native_16dbf0eb8268e105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16DBF0EB8268E105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16dbf0eb8268e105(regime);
                    bencher.iter(|| rust_16dbf0eb8268e105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16DBF0EB8268E105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16dbf0eb8268e105(regime);
                    bencher.iter(|| reference_16dbf0eb8268e105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D2C99071540747B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d2c99071540747b(regime);
                    bencher.iter(|| native_2d2c99071540747b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D2C99071540747B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d2c99071540747b(regime);
                    bencher.iter(|| rust_2d2c99071540747b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D2C99071540747B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d2c99071540747b(regime);
                    bencher.iter(|| reference_2d2c99071540747b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36A63A9B0C7A3765.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36a63a9b0c7a3765(regime);
                    bencher.iter(|| native_36a63a9b0c7a3765(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36A63A9B0C7A3765.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36a63a9b0c7a3765(regime);
                    bencher.iter(|| rust_36a63a9b0c7a3765(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36A63A9B0C7A3765.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36a63a9b0c7a3765(regime);
                    bencher.iter(|| reference_36a63a9b0c7a3765(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36E46BE3574EE466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36e46be3574ee466(regime);
                    bencher.iter(|| native_36e46be3574ee466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36E46BE3574EE466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36e46be3574ee466(regime);
                    bencher.iter(|| rust_36e46be3574ee466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36E46BE3574EE466.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36e46be3574ee466(regime);
                    bencher.iter(|| reference_36e46be3574ee466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DB32EC8F9047B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3db32ec8f9047b53(regime);
                    bencher.iter(|| rust_3db32ec8f9047b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DB32EC8F9047B53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3db32ec8f9047b53(regime);
                    bencher.iter(|| reference_3db32ec8f9047b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F76A151B5281BE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f76a151b5281be3(regime);
                    bencher.iter(|| native_3f76a151b5281be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F76A151B5281BE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f76a151b5281be3(regime);
                    bencher.iter(|| rust_3f76a151b5281be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F76A151B5281BE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f76a151b5281be3(regime);
                    bencher.iter(|| reference_3f76a151b5281be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44B7D32ADF493C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44b7d32adf493c89(regime);
                    bencher.iter(|| native_44b7d32adf493c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44B7D32ADF493C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44b7d32adf493c89(regime);
                    bencher.iter(|| rust_44b7d32adf493c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44B7D32ADF493C89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44b7d32adf493c89(regime);
                    bencher.iter(|| reference_44b7d32adf493c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47D16F62C6242FF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47d16f62c6242ff6(regime);
                    bencher.iter(|| native_47d16f62c6242ff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47D16F62C6242FF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47d16f62c6242ff6(regime);
                    bencher.iter(|| rust_47d16f62c6242ff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47D16F62C6242FF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47d16f62c6242ff6(regime);
                    bencher.iter(|| reference_47d16f62c6242ff6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FE9669FB47C0E17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fe9669fb47c0e17(regime);
                    bencher.iter(|| native_4fe9669fb47c0e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FE9669FB47C0E17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fe9669fb47c0e17(regime);
                    bencher.iter(|| rust_4fe9669fb47c0e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FE9669FB47C0E17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fe9669fb47c0e17(regime);
                    bencher.iter(|| reference_4fe9669fb47c0e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60C88B17D1417245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60c88b17d1417245(regime);
                    bencher.iter(|| native_60c88b17d1417245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60C88B17D1417245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60c88b17d1417245(regime);
                    bencher.iter(|| rust_60c88b17d1417245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60C88B17D1417245.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60c88b17d1417245(regime);
                    bencher.iter(|| reference_60c88b17d1417245(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A89FE84D0865BAE5 , RUST_A89FE84D0865BAE5 , REFERENCE_A89FE84D0865BAE5 , NATIVE_3B5396E84A0EDC3F , RUST_3B5396E84A0EDC3F , REFERENCE_3B5396E84A0EDC3F , NATIVE_60552890FE5B4538 , RUST_60552890FE5B4538 , REFERENCE_60552890FE5B4538 , NATIVE_611C3184D38D2EA0 , RUST_611C3184D38D2EA0 , REFERENCE_611C3184D38D2EA0 , NATIVE_0A8498BA36DD4331 , RUST_0A8498BA36DD4331 , REFERENCE_0A8498BA36DD4331 , NATIVE_AD64028E8BB3B0E2 , RUST_AD64028E8BB3B0E2 , REFERENCE_AD64028E8BB3B0E2 , NATIVE_086D85721F29259C , RUST_086D85721F29259C , REFERENCE_086D85721F29259C , NATIVE_0897898CAE6D932B , RUST_0897898CAE6D932B , REFERENCE_0897898CAE6D932B , NATIVE_93A9D8CFF603A34D , RUST_93A9D8CFF603A34D , REFERENCE_93A9D8CFF603A34D , RUST_7BA40228EFC28337 , REFERENCE_7BA40228EFC28337 , NATIVE_32E19B29F32351A6 , RUST_32E19B29F32351A6 , REFERENCE_32E19B29F32351A6 , NATIVE_530D4B73EDE885A9 , RUST_530D4B73EDE885A9 , REFERENCE_530D4B73EDE885A9 , NATIVE_1D915DAB757CF363 , RUST_1D915DAB757CF363 , REFERENCE_1D915DAB757CF363 , RUST_37CF40D0BF24C3E7 , REFERENCE_37CF40D0BF24C3E7 , NATIVE_47CCFC61D976D1ED , RUST_47CCFC61D976D1ED , REFERENCE_47CCFC61D976D1ED , RUST_67BB0658957DC95C , REFERENCE_67BB0658957DC95C , NATIVE_8C1B1A91DDB5C76C , RUST_8C1B1A91DDB5C76C , REFERENCE_8C1B1A91DDB5C76C , NATIVE_A938ED803B55F6A8 , RUST_A938ED803B55F6A8 , REFERENCE_A938ED803B55F6A8 , RUST_D015F1A2447D44D7 , REFERENCE_D015F1A2447D44D7 , NATIVE_C26C87BB144522B2 , RUST_C26C87BB144522B2 , REFERENCE_C26C87BB144522B2 , NATIVE_0E7405209F1B1D7B , RUST_0E7405209F1B1D7B , REFERENCE_0E7405209F1B1D7B , NATIVE_168B05244345FD77 , RUST_168B05244345FD77 , REFERENCE_168B05244345FD77 , NATIVE_16DBF0EB8268E105 , RUST_16DBF0EB8268E105 , REFERENCE_16DBF0EB8268E105 , NATIVE_2D2C99071540747B , RUST_2D2C99071540747B , REFERENCE_2D2C99071540747B , NATIVE_36A63A9B0C7A3765 , RUST_36A63A9B0C7A3765 , REFERENCE_36A63A9B0C7A3765 , NATIVE_36E46BE3574EE466 , RUST_36E46BE3574EE466 , REFERENCE_36E46BE3574EE466 , RUST_3DB32EC8F9047B53 , REFERENCE_3DB32EC8F9047B53 , NATIVE_3F76A151B5281BE3 , RUST_3F76A151B5281BE3 , REFERENCE_3F76A151B5281BE3 , NATIVE_44B7D32ADF493C89 , RUST_44B7D32ADF493C89 , REFERENCE_44B7D32ADF493C89 , NATIVE_47D16F62C6242FF6 , RUST_47D16F62C6242FF6 , REFERENCE_47D16F62C6242FF6 , NATIVE_4FE9669FB47C0E17 , RUST_4FE9669FB47C0E17 , REFERENCE_4FE9669FB47C0E17 , NATIVE_60C88B17D1417245 , RUST_60C88B17D1417245 , REFERENCE_60C88B17D1417245] , } , } ,);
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
