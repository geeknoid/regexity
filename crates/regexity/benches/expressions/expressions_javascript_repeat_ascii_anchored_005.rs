//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_005";
regexity::regex!(Native0, "^https?://", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^https?://", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^https?:\\/\\/registry\\.npmjs\\.org\\/",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^https?:\\/\\/registry\\.npmjs\\.org\\/",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^## (?:<small>)?\\[", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^## (?:<small>)?\\[", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\.\\.?\\/", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\.\\.?\\/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^https?:$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^https?:$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^eslint-disable-(?:next-)?line$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^eslint-disable-(?:next-)?line$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^Updated? docs\\.?$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^Updated? docs\\.?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^<(?:bg-)?position>#?$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^<(?:bg-)?position>#?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^Updated? builds?\\.?$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^Updated? builds?\\.?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\\b",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\b\\$?emit\\(['\"`]$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\b\\$?emit\\(['\"`]$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[/\\\\]+$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[/\\\\]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[ \\t\\r\\n]+$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[ \\t\\r\\n]+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[\\r\\n]+$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\r\\n]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[ \\t]+\\n*$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[ \\t]+\\n*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "=+$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "=+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\/{2,}$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\/{2,}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[,]+$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[,]+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\/+$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\/+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "!+$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "!+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\n+$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\n+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "-+$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "-+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[=]+$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[=]+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "={1,2}$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "={1,2}$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\/*$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\/*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(\\.)?$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(\\.)?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\/?$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\/?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\n?```$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\n?```$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?:\\/index)?\\.mdx$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?:\\/index)?\\.mdx$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "ui: ([a-zA-Z0-9_]+) *$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "ui: ([a-zA-Z0-9_]+) *$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\(([A-Za-z ]+)\\)$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\(([A-Za-z ]+)\\)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, " \\+0x[0-9a-fA-F]+$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, " \\+0x[0-9a-fA-F]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12631usize,
        id: "7f5c186a7a557dc1",
        pattern: "^https?://",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/schemas/plugins/schemes/HttpUriPlugin.check.js",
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
        index: 12666usize,
        id: "8db2fcac9203dc35",
        pattern: "^https?:\\/\\/registry\\.npmjs\\.org\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 8659usize,
        id: "99f9853f541a4b50",
        pattern: "^## (?:<small>)?\\[",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/scripts/mergeChangelog.ts",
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
        index: 11789usize,
        id: "b1b3c3793a9f01e7",
        pattern: "^\\.\\.?\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 12628usize,
        id: "52d7bb114fbab815",
        pattern: "^https?:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/open-url.js",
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
        index: 12492usize,
        id: "a386083b07f78e63",
        pattern: "^eslint-disable-(?:next-)?line$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/languages/js/source-code/source-code.js",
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
        index: 10885usize,
        id: "9b61baec5d421559",
        pattern: "^Updated? docs\\.?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 10567usize,
        id: "cab79f1e2a993a91",
        pattern: "^<(?:bg-)?position>#?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 10884usize,
        id: "bda3989d0fbf4a5a",
        pattern: "^Updated? builds?\\.?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 7822usize,
        id: "229153ea87ccaee6",
        pattern: "\\b[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7840usize,
        id: "30030a1cb08c39b6",
        pattern: "\\b\\$?emit\\(['\"`]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 5476usize,
        id: "213cdf4bf7282ff9",
        pattern: "[/\\\\]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-haste-map/src/lib/walk.ts",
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
        index: 5304usize,
        id: "82f0c46a22e45ba2",
        pattern: "[ \\t\\r\\n]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 5716usize,
        id: "c2932adca9ee0f06",
        pattern: "[\\r\\n]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-shell/sources/index.ts",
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
        index: 5313usize,
        id: "2d08f5d469ec1876",
        pattern: "[ \\t]+\\n*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/utilities.js",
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
        index: 4490usize,
        id: "690d79182c9506c7",
        pattern: "=+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/arborist/isolated-reifier.js",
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
        index: 6904usize,
        id: "6bf4d0452700e7e2",
        pattern: "\\/{2,}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/path.ts",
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
        index: 5420usize,
        id: "9d43a387777fe962",
        pattern: "[,]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 6809usize,
        id: "a44e8a3c62658a63",
        pattern: "\\/+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/inspection/commands/src/bugs/index.ts",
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
        index: 253usize,
        id: "bbd01517ca758093",
        pattern: "!+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ContextModuleFactory.js",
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
        index: 8068usize,
        id: "d742613da13be0d8",
        pattern: "\\n+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/oxc.ts",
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
        index: 3309usize,
        id: "de75c917de151c17",
        pattern: "-+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/shared.ts",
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
        index: 5544usize,
        id: "e7d50d0a3a087ac7",
        pattern: "[=]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 4506usize,
        id: "88b9a6f7e10060b3",
        pattern: "={1,2}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 6807usize,
        id: "a44b6c3c62632192",
        pattern: "\\/*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-rss/src/util.ts",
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
        index: 2616usize,
        id: "1b115f3e7695d817",
        pattern: "(\\.)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/resolution.ts",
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
        index: 6813usize,
        id: "a40a9a3c622bd8c7",
        pattern: "\\/?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/arborist/reify.js",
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
        index: 8074usize,
        id: "a5d228d06e30c75c",
        pattern: "\\n?```$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 966usize,
        id: "ec55665174502ea2",
        pattern: "(?:\\/index)?\\.mdx$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/utils.ts",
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
        index: 13834usize,
        id: "fa176ee49fc69b00",
        pattern: "ui: ([a-zA-Z0-9_]+) *$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/threejs-primitives.js",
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
        index: 6388usize,
        id: "a65808ad087cf0bc",
        pattern: "\\(([A-Za-z ]+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-libzip/sources/libzipAsync.js",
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
        index: 167usize,
        id: "30a11136bcee8281",
        pattern: " \\+0x[0-9a-fA-F]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/client.ts",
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
    fn setup_rust_7f5c186a7a557dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F5C186A7A557DC1, GROUP_NAME, "count_rust_https_7f5c186a7a557dc1")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f5c186a7a557dc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f5c186a7a557dc1)]
    fn rust_7f5c186a7a557dc1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f5c186a7a557dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f5c186a7a557dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F5C186A7A557DC1,
        GROUP_NAME,
        "count_rust_https_7f5c186a7a557dc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f5c186a7a557dc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f5c186a7a557dc1)]
    fn reference_7f5c186a7a557dc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f5c186a7a557dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8db2fcac9203dc35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DB2FCAC9203DC35,
        GROUP_NAME,
        "count_rust_https_registry_npmjs_org_8db2fcac9203dc35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8db2fcac9203dc35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8db2fcac9203dc35)]
    fn rust_8db2fcac9203dc35(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8db2fcac9203dc35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8db2fcac9203dc35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DB2FCAC9203DC35,
        GROUP_NAME,
        "count_rust_https_registry_npmjs_org_8db2fcac9203dc35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8db2fcac9203dc35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8db2fcac9203dc35)]
    fn reference_8db2fcac9203dc35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8db2fcac9203dc35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99f9853f541a4b50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99F9853F541A4B50, GROUP_NAME, "count_rust_small_99f9853f541a4b50")]
    #[bench::empty(args = (0usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99f9853f541a4b50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99f9853f541a4b50)]
    fn rust_99f9853f541a4b50(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99f9853f541a4b50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99f9853f541a4b50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99F9853F541A4B50,
        GROUP_NAME,
        "count_rust_small_99f9853f541a4b50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99f9853f541a4b50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99f9853f541a4b50)]
    fn reference_99f9853f541a4b50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99f9853f541a4b50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1b3c3793a9f01e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1B3C3793A9F01E7,
        GROUP_NAME,
        "count_rust_pattern_b1b3c3793a9f01e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1b3c3793a9f01e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1b3c3793a9f01e7)]
    fn rust_b1b3c3793a9f01e7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1b3c3793a9f01e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1b3c3793a9f01e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1B3C3793A9F01E7,
        GROUP_NAME,
        "count_rust_pattern_b1b3c3793a9f01e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1b3c3793a9f01e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1b3c3793a9f01e7)]
    fn reference_b1b3c3793a9f01e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1b3c3793a9f01e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52d7bb114fbab815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_52D7BB114FBAB815, GROUP_NAME, "count_rust_https_52d7bb114fbab815")]
    #[bench::empty(args = (0usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52d7bb114fbab815)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52d7bb114fbab815)]
    fn rust_52d7bb114fbab815(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52d7bb114fbab815"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52d7bb114fbab815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52D7BB114FBAB815,
        GROUP_NAME,
        "count_rust_https_52d7bb114fbab815"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52d7bb114fbab815)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52d7bb114fbab815)]
    fn reference_52d7bb114fbab815(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52d7bb114fbab815"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a386083b07f78e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A386083B07F78E63,
        GROUP_NAME,
        "count_rust_eslint_disable_next_line_a386083b07f78e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a386083b07f78e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a386083b07f78e63)]
    fn rust_a386083b07f78e63(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a386083b07f78e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a386083b07f78e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A386083B07F78E63,
        GROUP_NAME,
        "count_rust_eslint_disable_next_line_a386083b07f78e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a386083b07f78e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a386083b07f78e63)]
    fn reference_a386083b07f78e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a386083b07f78e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b61baec5d421559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B61BAEC5D421559,
        GROUP_NAME,
        "count_rust_updated_docs_9b61baec5d421559"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b61baec5d421559)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b61baec5d421559)]
    fn rust_9b61baec5d421559(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b61baec5d421559"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b61baec5d421559(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B61BAEC5D421559,
        GROUP_NAME,
        "count_rust_updated_docs_9b61baec5d421559"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b61baec5d421559)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b61baec5d421559)]
    fn reference_9b61baec5d421559(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b61baec5d421559"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cab79f1e2a993a91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAB79F1E2A993A91,
        GROUP_NAME,
        "count_rust_bg_position_cab79f1e2a993a91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cab79f1e2a993a91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cab79f1e2a993a91)]
    fn rust_cab79f1e2a993a91(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cab79f1e2a993a91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cab79f1e2a993a91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAB79F1E2A993A91,
        GROUP_NAME,
        "count_rust_bg_position_cab79f1e2a993a91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cab79f1e2a993a91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cab79f1e2a993a91)]
    fn reference_cab79f1e2a993a91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cab79f1e2a993a91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bda3989d0fbf4a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDA3989D0FBF4A5A,
        GROUP_NAME,
        "count_rust_updated_builds_bda3989d0fbf4a5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bda3989d0fbf4a5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bda3989d0fbf4a5a)]
    fn rust_bda3989d0fbf4a5a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bda3989d0fbf4a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bda3989d0fbf4a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDA3989D0FBF4A5A,
        GROUP_NAME,
        "count_rust_updated_builds_bda3989d0fbf4a5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bda3989d0fbf4a5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bda3989d0fbf4a5a)]
    fn reference_bda3989d0fbf4a5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bda3989d0fbf4a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_229153ea87ccaee6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_229153EA87CCAEE6,
        GROUP_NAME,
        "count_javascript_b_0_9a_fa_229153ea87ccaee6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::space_run(args = (8usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::alternating(args = (10usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_229153ea87ccaee6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_229153ea87ccaee6)]
    fn native_229153ea87ccaee6(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_229153ea87ccaee6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_229153ea87ccaee6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_229153EA87CCAEE6,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_229153ea87ccaee6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_229153ea87ccaee6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_229153ea87ccaee6)]
    fn rust_229153ea87ccaee6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_229153ea87ccaee6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_229153ea87ccaee6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_229153EA87CCAEE6,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_229153ea87ccaee6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_229153ea87ccaee6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_229153ea87ccaee6)]
    fn reference_229153ea87ccaee6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_229153ea87ccaee6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30030a1cb08c39b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30030A1CB08C39B6,
        GROUP_NAME,
        "count_javascript_b_emit_30030a1cb08c39b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30030a1cb08c39b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30030a1cb08c39b6)]
    fn native_30030a1cb08c39b6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30030a1cb08c39b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30030a1cb08c39b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30030A1CB08C39B6,
        GROUP_NAME,
        "count_rust_b_emit_30030a1cb08c39b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30030a1cb08c39b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30030a1cb08c39b6)]
    fn rust_30030a1cb08c39b6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30030a1cb08c39b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30030a1cb08c39b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30030A1CB08C39B6,
        GROUP_NAME,
        "count_rust_b_emit_30030a1cb08c39b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30030a1cb08c39b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30030a1cb08c39b6)]
    fn reference_30030a1cb08c39b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30030a1cb08c39b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_213cdf4bf7282ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_213CDF4BF7282FF9,
        GROUP_NAME,
        "count_rust_pattern_213cdf4bf7282ff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_213cdf4bf7282ff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_213cdf4bf7282ff9)]
    fn rust_213cdf4bf7282ff9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_213cdf4bf7282ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_213cdf4bf7282ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_213CDF4BF7282FF9,
        GROUP_NAME,
        "count_rust_pattern_213cdf4bf7282ff9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_213cdf4bf7282ff9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_213cdf4bf7282ff9)]
    fn reference_213cdf4bf7282ff9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_213cdf4bf7282ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82f0c46a22e45ba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_82F0C46A22E45BA2, GROUP_NAME, "count_rust_t_r_n_82f0c46a22e45ba2")]
    #[bench::empty(args = (0usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82f0c46a22e45ba2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82f0c46a22e45ba2)]
    fn rust_82f0c46a22e45ba2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82f0c46a22e45ba2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82f0c46a22e45ba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82F0C46A22E45BA2,
        GROUP_NAME,
        "count_rust_t_r_n_82f0c46a22e45ba2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82f0c46a22e45ba2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82f0c46a22e45ba2)]
    fn reference_82f0c46a22e45ba2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82f0c46a22e45ba2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2932adca9ee0f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C2932ADCA9EE0F06, GROUP_NAME, "count_rust_r_n_c2932adca9ee0f06")]
    #[bench::empty(args = (0usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2932adca9ee0f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2932adca9ee0f06)]
    fn rust_c2932adca9ee0f06(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2932adca9ee0f06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2932adca9ee0f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2932ADCA9EE0F06,
        GROUP_NAME,
        "count_rust_r_n_c2932adca9ee0f06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2932adca9ee0f06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2932adca9ee0f06)]
    fn reference_c2932adca9ee0f06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2932adca9ee0f06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d08f5d469ec1876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D08F5D469EC1876, GROUP_NAME, "count_rust_t_n_2d08f5d469ec1876")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d08f5d469ec1876)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d08f5d469ec1876)]
    fn rust_2d08f5d469ec1876(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d08f5d469ec1876"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d08f5d469ec1876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D08F5D469EC1876,
        GROUP_NAME,
        "count_rust_t_n_2d08f5d469ec1876"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d08f5d469ec1876)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d08f5d469ec1876)]
    fn reference_2d08f5d469ec1876(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d08f5d469ec1876"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_690d79182c9506c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_690D79182C9506C7,
        GROUP_NAME,
        "count_rust_pattern_690d79182c9506c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_690d79182c9506c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_690d79182c9506c7)]
    fn rust_690d79182c9506c7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_690d79182c9506c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_690d79182c9506c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_690D79182C9506C7,
        GROUP_NAME,
        "count_rust_pattern_690d79182c9506c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_690d79182c9506c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_690d79182c9506c7)]
    fn reference_690d79182c9506c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_690d79182c9506c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bf4d0452700e7e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BF4D0452700E7E2, GROUP_NAME, "count_rust_2_6bf4d0452700e7e2")]
    #[bench::empty(args = (0usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bf4d0452700e7e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bf4d0452700e7e2)]
    fn rust_6bf4d0452700e7e2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bf4d0452700e7e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bf4d0452700e7e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BF4D0452700E7E2,
        GROUP_NAME,
        "count_rust_2_6bf4d0452700e7e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bf4d0452700e7e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bf4d0452700e7e2)]
    fn reference_6bf4d0452700e7e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bf4d0452700e7e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d43a387777fe962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D43A387777FE962,
        GROUP_NAME,
        "count_rust_pattern_9d43a387777fe962"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d43a387777fe962)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d43a387777fe962)]
    fn rust_9d43a387777fe962(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d43a387777fe962"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d43a387777fe962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D43A387777FE962,
        GROUP_NAME,
        "count_rust_pattern_9d43a387777fe962"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d43a387777fe962)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d43a387777fe962)]
    fn reference_9d43a387777fe962(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d43a387777fe962"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a44e8a3c62658a63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A44E8A3C62658A63,
        GROUP_NAME,
        "count_rust_pattern_a44e8a3c62658a63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a44e8a3c62658a63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a44e8a3c62658a63)]
    fn rust_a44e8a3c62658a63(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a44e8a3c62658a63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a44e8a3c62658a63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A44E8A3C62658A63,
        GROUP_NAME,
        "count_rust_pattern_a44e8a3c62658a63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a44e8a3c62658a63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a44e8a3c62658a63)]
    fn reference_a44e8a3c62658a63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a44e8a3c62658a63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbd01517ca758093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBD01517CA758093,
        GROUP_NAME,
        "count_rust_pattern_bbd01517ca758093"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbd01517ca758093)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbd01517ca758093)]
    fn rust_bbd01517ca758093(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbd01517ca758093"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbd01517ca758093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBD01517CA758093,
        GROUP_NAME,
        "count_rust_pattern_bbd01517ca758093"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbd01517ca758093)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbd01517ca758093)]
    fn reference_bbd01517ca758093(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbd01517ca758093"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d742613da13be0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D742613DA13BE0D8, GROUP_NAME, "count_rust_n_d742613da13be0d8")]
    #[bench::empty(args = (0usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d742613da13be0d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d742613da13be0d8)]
    fn rust_d742613da13be0d8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d742613da13be0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d742613da13be0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D742613DA13BE0D8,
        GROUP_NAME,
        "count_rust_n_d742613da13be0d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d742613da13be0d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d742613da13be0d8)]
    fn reference_d742613da13be0d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d742613da13be0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de75c917de151c17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE75C917DE151C17,
        GROUP_NAME,
        "count_rust_pattern_de75c917de151c17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de75c917de151c17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de75c917de151c17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de75c917de151c17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de75c917de151c17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de75c917de151c17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de75c917de151c17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de75c917de151c17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de75c917de151c17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de75c917de151c17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de75c917de151c17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de75c917de151c17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de75c917de151c17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de75c917de151c17)]
    fn rust_de75c917de151c17(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de75c917de151c17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de75c917de151c17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE75C917DE151C17,
        GROUP_NAME,
        "count_rust_pattern_de75c917de151c17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de75c917de151c17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de75c917de151c17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de75c917de151c17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de75c917de151c17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de75c917de151c17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de75c917de151c17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de75c917de151c17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de75c917de151c17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de75c917de151c17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de75c917de151c17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de75c917de151c17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de75c917de151c17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de75c917de151c17)]
    fn reference_de75c917de151c17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de75c917de151c17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7d50d0a3a087ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7D50D0A3A087AC7,
        GROUP_NAME,
        "count_rust_pattern_e7d50d0a3a087ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7d50d0a3a087ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7d50d0a3a087ac7)]
    fn rust_e7d50d0a3a087ac7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7d50d0a3a087ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7d50d0a3a087ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7D50D0A3A087AC7,
        GROUP_NAME,
        "count_rust_pattern_e7d50d0a3a087ac7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7d50d0a3a087ac7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7d50d0a3a087ac7)]
    fn reference_e7d50d0a3a087ac7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7d50d0a3a087ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88b9a6f7e10060b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_88B9A6F7E10060B3, GROUP_NAME, "count_rust_1_2_88b9a6f7e10060b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88b9a6f7e10060b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88b9a6f7e10060b3)]
    fn rust_88b9a6f7e10060b3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88b9a6f7e10060b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88b9a6f7e10060b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88B9A6F7E10060B3,
        GROUP_NAME,
        "count_rust_1_2_88b9a6f7e10060b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88b9a6f7e10060b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88b9a6f7e10060b3)]
    fn reference_88b9a6f7e10060b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88b9a6f7e10060b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a44b6c3c62632192(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A44B6C3C62632192,
        GROUP_NAME,
        "count_rust_pattern_a44b6c3c62632192"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a44b6c3c62632192)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a44b6c3c62632192)]
    fn rust_a44b6c3c62632192(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a44b6c3c62632192"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a44b6c3c62632192(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A44B6C3C62632192,
        GROUP_NAME,
        "count_rust_pattern_a44b6c3c62632192"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a44b6c3c62632192)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a44b6c3c62632192)]
    fn reference_a44b6c3c62632192(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a44b6c3c62632192"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b115f3e7695d817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B115F3E7695D817,
        GROUP_NAME,
        "count_rust_pattern_1b115f3e7695d817"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b115f3e7695d817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b115f3e7695d817)]
    fn rust_1b115f3e7695d817(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b115f3e7695d817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b115f3e7695d817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B115F3E7695D817,
        GROUP_NAME,
        "count_rust_pattern_1b115f3e7695d817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b115f3e7695d817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b115f3e7695d817)]
    fn reference_1b115f3e7695d817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b115f3e7695d817"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a40a9a3c622bd8c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A40A9A3C622BD8C7,
        GROUP_NAME,
        "count_rust_pattern_a40a9a3c622bd8c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a40a9a3c622bd8c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a40a9a3c622bd8c7)]
    fn rust_a40a9a3c622bd8c7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a40a9a3c622bd8c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a40a9a3c622bd8c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A40A9A3C622BD8C7,
        GROUP_NAME,
        "count_rust_pattern_a40a9a3c622bd8c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a40a9a3c622bd8c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a40a9a3c622bd8c7)]
    fn reference_a40a9a3c622bd8c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a40a9a3c622bd8c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5d228d06e30c75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5D228D06E30C75C, GROUP_NAME, "count_rust_n_a5d228d06e30c75c")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5d228d06e30c75c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5d228d06e30c75c)]
    fn rust_a5d228d06e30c75c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5d228d06e30c75c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5d228d06e30c75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5D228D06E30C75C,
        GROUP_NAME,
        "count_rust_n_a5d228d06e30c75c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5d228d06e30c75c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5d228d06e30c75c)]
    fn reference_a5d228d06e30c75c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5d228d06e30c75c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec55665174502ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC55665174502EA2,
        GROUP_NAME,
        "count_rust_index_mdx_ec55665174502ea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec55665174502ea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec55665174502ea2)]
    fn rust_ec55665174502ea2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec55665174502ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec55665174502ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC55665174502EA2,
        GROUP_NAME,
        "count_rust_index_mdx_ec55665174502ea2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec55665174502ea2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec55665174502ea2)]
    fn reference_ec55665174502ea2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec55665174502ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa176ee49fc69b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA176EE49FC69B00,
        GROUP_NAME,
        "count_rust_ui_a_za_z0_fa176ee49fc69b00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa176ee49fc69b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa176ee49fc69b00)]
    fn rust_fa176ee49fc69b00(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa176ee49fc69b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa176ee49fc69b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA176EE49FC69B00,
        GROUP_NAME,
        "count_rust_ui_a_za_z0_fa176ee49fc69b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa176ee49fc69b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa176ee49fc69b00)]
    fn reference_fa176ee49fc69b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa176ee49fc69b00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a65808ad087cf0bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A65808AD087CF0BC,
        GROUP_NAME,
        "count_rust_a_za_z_a65808ad087cf0bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a65808ad087cf0bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a65808ad087cf0bc)]
    fn rust_a65808ad087cf0bc(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a65808ad087cf0bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a65808ad087cf0bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A65808AD087CF0BC,
        GROUP_NAME,
        "count_rust_a_za_z_a65808ad087cf0bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a65808ad087cf0bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a65808ad087cf0bc)]
    fn reference_a65808ad087cf0bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a65808ad087cf0bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30a11136bcee8281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30A11136BCEE8281,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_30a11136bcee8281"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30a11136bcee8281)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30a11136bcee8281)]
    fn rust_30a11136bcee8281(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30a11136bcee8281"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30a11136bcee8281(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30A11136BCEE8281,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_30a11136bcee8281"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30a11136bcee8281)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30a11136bcee8281)]
    fn reference_30a11136bcee8281(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30a11136bcee8281"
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
                criterion::BenchmarkId::new(RUST_7F5C186A7A557DC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f5c186a7a557dc1(regime);
                    bencher.iter(|| rust_7f5c186a7a557dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F5C186A7A557DC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f5c186a7a557dc1(regime);
                    bencher.iter(|| reference_7f5c186a7a557dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DB2FCAC9203DC35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8db2fcac9203dc35(regime);
                    bencher.iter(|| rust_8db2fcac9203dc35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DB2FCAC9203DC35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8db2fcac9203dc35(regime);
                    bencher.iter(|| reference_8db2fcac9203dc35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99F9853F541A4B50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99f9853f541a4b50(regime);
                    bencher.iter(|| rust_99f9853f541a4b50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99F9853F541A4B50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99f9853f541a4b50(regime);
                    bencher.iter(|| reference_99f9853f541a4b50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1B3C3793A9F01E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1b3c3793a9f01e7(regime);
                    bencher.iter(|| rust_b1b3c3793a9f01e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1B3C3793A9F01E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1b3c3793a9f01e7(regime);
                    bencher.iter(|| reference_b1b3c3793a9f01e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52D7BB114FBAB815.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52d7bb114fbab815(regime);
                    bencher.iter(|| rust_52d7bb114fbab815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52D7BB114FBAB815.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52d7bb114fbab815(regime);
                    bencher.iter(|| reference_52d7bb114fbab815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A386083B07F78E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a386083b07f78e63(regime);
                    bencher.iter(|| rust_a386083b07f78e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A386083B07F78E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a386083b07f78e63(regime);
                    bencher.iter(|| reference_a386083b07f78e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B61BAEC5D421559.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b61baec5d421559(regime);
                    bencher.iter(|| rust_9b61baec5d421559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B61BAEC5D421559.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b61baec5d421559(regime);
                    bencher.iter(|| reference_9b61baec5d421559(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAB79F1E2A993A91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cab79f1e2a993a91(regime);
                    bencher.iter(|| rust_cab79f1e2a993a91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAB79F1E2A993A91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cab79f1e2a993a91(regime);
                    bencher.iter(|| reference_cab79f1e2a993a91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDA3989D0FBF4A5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bda3989d0fbf4a5a(regime);
                    bencher.iter(|| rust_bda3989d0fbf4a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDA3989D0FBF4A5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bda3989d0fbf4a5a(regime);
                    bencher.iter(|| reference_bda3989d0fbf4a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_229153EA87CCAEE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_229153ea87ccaee6(regime);
                    bencher.iter(|| native_229153ea87ccaee6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_229153EA87CCAEE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_229153ea87ccaee6(regime);
                    bencher.iter(|| rust_229153ea87ccaee6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_229153EA87CCAEE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_229153ea87ccaee6(regime);
                    bencher.iter(|| reference_229153ea87ccaee6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30030A1CB08C39B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30030a1cb08c39b6(regime);
                    bencher.iter(|| native_30030a1cb08c39b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30030A1CB08C39B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30030a1cb08c39b6(regime);
                    bencher.iter(|| rust_30030a1cb08c39b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30030A1CB08C39B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30030a1cb08c39b6(regime);
                    bencher.iter(|| reference_30030a1cb08c39b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_213CDF4BF7282FF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_213cdf4bf7282ff9(regime);
                    bencher.iter(|| rust_213cdf4bf7282ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_213CDF4BF7282FF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_213cdf4bf7282ff9(regime);
                    bencher.iter(|| reference_213cdf4bf7282ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82F0C46A22E45BA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82f0c46a22e45ba2(regime);
                    bencher.iter(|| rust_82f0c46a22e45ba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82F0C46A22E45BA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82f0c46a22e45ba2(regime);
                    bencher.iter(|| reference_82f0c46a22e45ba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2932ADCA9EE0F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2932adca9ee0f06(regime);
                    bencher.iter(|| rust_c2932adca9ee0f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2932ADCA9EE0F06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2932adca9ee0f06(regime);
                    bencher.iter(|| reference_c2932adca9ee0f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D08F5D469EC1876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d08f5d469ec1876(regime);
                    bencher.iter(|| rust_2d08f5d469ec1876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D08F5D469EC1876.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d08f5d469ec1876(regime);
                    bencher.iter(|| reference_2d08f5d469ec1876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_690D79182C9506C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_690d79182c9506c7(regime);
                    bencher.iter(|| rust_690d79182c9506c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_690D79182C9506C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_690d79182c9506c7(regime);
                    bencher.iter(|| reference_690d79182c9506c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BF4D0452700E7E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bf4d0452700e7e2(regime);
                    bencher.iter(|| rust_6bf4d0452700e7e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BF4D0452700E7E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bf4d0452700e7e2(regime);
                    bencher.iter(|| reference_6bf4d0452700e7e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D43A387777FE962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d43a387777fe962(regime);
                    bencher.iter(|| rust_9d43a387777fe962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D43A387777FE962.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d43a387777fe962(regime);
                    bencher.iter(|| reference_9d43a387777fe962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A44E8A3C62658A63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a44e8a3c62658a63(regime);
                    bencher.iter(|| rust_a44e8a3c62658a63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A44E8A3C62658A63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a44e8a3c62658a63(regime);
                    bencher.iter(|| reference_a44e8a3c62658a63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBD01517CA758093.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbd01517ca758093(regime);
                    bencher.iter(|| rust_bbd01517ca758093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBD01517CA758093.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbd01517ca758093(regime);
                    bencher.iter(|| reference_bbd01517ca758093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D742613DA13BE0D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d742613da13be0d8(regime);
                    bencher.iter(|| rust_d742613da13be0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D742613DA13BE0D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d742613da13be0d8(regime);
                    bencher.iter(|| reference_d742613da13be0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE75C917DE151C17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de75c917de151c17(regime);
                    bencher.iter(|| rust_de75c917de151c17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE75C917DE151C17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de75c917de151c17(regime);
                    bencher.iter(|| reference_de75c917de151c17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7D50D0A3A087AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7d50d0a3a087ac7(regime);
                    bencher.iter(|| rust_e7d50d0a3a087ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7D50D0A3A087AC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7d50d0a3a087ac7(regime);
                    bencher.iter(|| reference_e7d50d0a3a087ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88B9A6F7E10060B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88b9a6f7e10060b3(regime);
                    bencher.iter(|| rust_88b9a6f7e10060b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88B9A6F7E10060B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88b9a6f7e10060b3(regime);
                    bencher.iter(|| reference_88b9a6f7e10060b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A44B6C3C62632192.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a44b6c3c62632192(regime);
                    bencher.iter(|| rust_a44b6c3c62632192(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A44B6C3C62632192.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a44b6c3c62632192(regime);
                    bencher.iter(|| reference_a44b6c3c62632192(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B115F3E7695D817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b115f3e7695d817(regime);
                    bencher.iter(|| rust_1b115f3e7695d817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B115F3E7695D817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b115f3e7695d817(regime);
                    bencher.iter(|| reference_1b115f3e7695d817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A40A9A3C622BD8C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a40a9a3c622bd8c7(regime);
                    bencher.iter(|| rust_a40a9a3c622bd8c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A40A9A3C622BD8C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a40a9a3c622bd8c7(regime);
                    bencher.iter(|| reference_a40a9a3c622bd8c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5D228D06E30C75C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5d228d06e30c75c(regime);
                    bencher.iter(|| rust_a5d228d06e30c75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5D228D06E30C75C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5d228d06e30c75c(regime);
                    bencher.iter(|| reference_a5d228d06e30c75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC55665174502EA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec55665174502ea2(regime);
                    bencher.iter(|| rust_ec55665174502ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC55665174502EA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec55665174502ea2(regime);
                    bencher.iter(|| reference_ec55665174502ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA176EE49FC69B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa176ee49fc69b00(regime);
                    bencher.iter(|| rust_fa176ee49fc69b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA176EE49FC69B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa176ee49fc69b00(regime);
                    bencher.iter(|| reference_fa176ee49fc69b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A65808AD087CF0BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a65808ad087cf0bc(regime);
                    bencher.iter(|| rust_a65808ad087cf0bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A65808AD087CF0BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a65808ad087cf0bc(regime);
                    bencher.iter(|| reference_a65808ad087cf0bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30A11136BCEE8281.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30a11136bcee8281(regime);
                    bencher.iter(|| rust_30a11136bcee8281(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30A11136BCEE8281.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30a11136bcee8281(regime);
                    bencher.iter(|| reference_30a11136bcee8281(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7F5C186A7A557DC1 , REFERENCE_7F5C186A7A557DC1 , RUST_8DB2FCAC9203DC35 , REFERENCE_8DB2FCAC9203DC35 , RUST_99F9853F541A4B50 , REFERENCE_99F9853F541A4B50 , RUST_B1B3C3793A9F01E7 , REFERENCE_B1B3C3793A9F01E7 , RUST_52D7BB114FBAB815 , REFERENCE_52D7BB114FBAB815 , RUST_A386083B07F78E63 , REFERENCE_A386083B07F78E63 , RUST_9B61BAEC5D421559 , REFERENCE_9B61BAEC5D421559 , RUST_CAB79F1E2A993A91 , REFERENCE_CAB79F1E2A993A91 , RUST_BDA3989D0FBF4A5A , REFERENCE_BDA3989D0FBF4A5A , NATIVE_229153EA87CCAEE6 , RUST_229153EA87CCAEE6 , REFERENCE_229153EA87CCAEE6 , NATIVE_30030A1CB08C39B6 , RUST_30030A1CB08C39B6 , REFERENCE_30030A1CB08C39B6 , RUST_213CDF4BF7282FF9 , REFERENCE_213CDF4BF7282FF9 , RUST_82F0C46A22E45BA2 , REFERENCE_82F0C46A22E45BA2 , RUST_C2932ADCA9EE0F06 , REFERENCE_C2932ADCA9EE0F06 , RUST_2D08F5D469EC1876 , REFERENCE_2D08F5D469EC1876 , RUST_690D79182C9506C7 , REFERENCE_690D79182C9506C7 , RUST_6BF4D0452700E7E2 , REFERENCE_6BF4D0452700E7E2 , RUST_9D43A387777FE962 , REFERENCE_9D43A387777FE962 , RUST_A44E8A3C62658A63 , REFERENCE_A44E8A3C62658A63 , RUST_BBD01517CA758093 , REFERENCE_BBD01517CA758093 , RUST_D742613DA13BE0D8 , REFERENCE_D742613DA13BE0D8 , RUST_DE75C917DE151C17 , REFERENCE_DE75C917DE151C17 , RUST_E7D50D0A3A087AC7 , REFERENCE_E7D50D0A3A087AC7 , RUST_88B9A6F7E10060B3 , REFERENCE_88B9A6F7E10060B3 , RUST_A44B6C3C62632192 , REFERENCE_A44B6C3C62632192 , RUST_1B115F3E7695D817 , REFERENCE_1B115F3E7695D817 , RUST_A40A9A3C622BD8C7 , REFERENCE_A40A9A3C622BD8C7 , RUST_A5D228D06E30C75C , REFERENCE_A5D228D06E30C75C , RUST_EC55665174502EA2 , REFERENCE_EC55665174502EA2 , RUST_FA176EE49FC69B00 , REFERENCE_FA176EE49FC69B00 , RUST_A65808AD087CF0BC , REFERENCE_A65808AD087CF0BC , RUST_30A11136BCEE8281 , REFERENCE_30A11136BCEE8281] , } , } ,);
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
