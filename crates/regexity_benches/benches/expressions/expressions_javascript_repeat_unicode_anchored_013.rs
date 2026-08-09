//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_013";
regexity::regex!(Native0, "[\\\\/]?\\*.*$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\\\\/]?\\*.*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^.,\\w]([\\d.,]+)$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^.,\\w]([\\d.,]+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^\\\\](\\\\\\\\)*\"$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^\\\\](\\\\\\\\)*\"$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^\\\\];\\s*$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^\\\\];\\s*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\$type([A-Z]\\w+)\\b", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\$type([A-Z]\\w+)\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    " (?<version>\\d+\\.\\d+\\.\\d+)\\n$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, " (?<version>\\d+\\.\\d+\\.\\d+)\\n$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "WebDriver BiDi listening on (ws:\\/\\/.*)$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "WebDriver BiDi listening on (ws:\\/\\/.*)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "press (.+?) to (.+)$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "press (.+?) to (.+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\/\\/ @sync: (.+)$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\/\\/ @sync: (.+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\/([^/]+)\\.js$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\/([^/]+)\\.js$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\.webpack\\[([^\\]]+)\\]$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\.webpack\\[([^\\]]+)\\]$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, ":(\\d+):\\d+\\)$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, ":(\\d+):\\d+\\)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\((.*):\\d+:\\d+\\)$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\((.*):\\d+:\\d+\\)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "<style\\b[^>]*>([\\s\\S]*?)<\\/style>",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "<style\\b[^>]*>([\\s\\S]*?)<\\/style>",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "postcss-load-config[\\\\/].*\\.d\\.ts$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "postcss-load-config[\\\\/].*\\.d\\.ts$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\.module\\.\\w+$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\.module\\.\\w+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, " in goroutine \\d+$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, " in goroutine \\d+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, ":\\d+$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, ":\\d+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.[^/]+$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.[^/]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\.[^.]+$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\.[^.]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\.[^./\\\\]+$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\.[^./\\\\]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.story\\.\\w+$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.story\\.\\w+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\.\\w+$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\.\\w+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\/[^/]+\\.\\w+$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\/[^/]+\\.\\w+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, " \\(\\d+:\\d+\\)$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, " \\(\\d+:\\d+\\)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, " at \\d+:\\d+-\\d+$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, " at \\d+:\\d+-\\d+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "wire:[^\\s]*?$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "wire:[^\\s]*?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\n[^\\S\\n]*$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\n[^\\S\\n]*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "#.*$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "#.*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "-.*$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "-.*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\?.*$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\?.*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\n>\\s*$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\n>\\s*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5661usize,
        id: "98ea810b0fcae607",
        pattern: "[\\\\/]?\\*.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModule.js",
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
        index: 5884usize,
        id: "8ff062861fecfcb4",
        pattern: "[^.,\\w]([\\d.,]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/selectorGenerator.ts",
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
        index: 5974usize,
        id: "cba117cd89de9250",
        pattern: "[^\\\\](\\\\\\\\)*\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 5975usize,
        id: "5211e984f3c3999b",
        pattern: "[^\\\\];\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/modules/style.ts",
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
        index: 6346usize,
        id: "f3f0db8b41b1ea00",
        pattern: "\\$type([A-Z]\\w+)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/generate-buffer-parsers.js",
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
        index: 110usize,
        id: "e822850685249af4",
        pattern: " (?<version>\\d+\\.\\d+\\.\\d+)\\n$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 5239usize,
        id: "0df931f2d555d540",
        pattern: "WebDriver BiDi listening on (ws:\\/\\/.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/bidi/bidiFirefox.ts",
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
        index: 13658usize,
        id: "7f3d6670494fa65e",
        pattern: "press (.+?) to (.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/logger/vite.ts",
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
        index: 6869usize,
        id: "f1e06844672855c6",
        pattern: "\\/\\/ @sync: (.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/typescript/scripts/generateSync.ts",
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
        index: 6803usize,
        id: "68456cf5863a9df4",
        pattern: "\\/([^/]+)\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 6785usize,
        id: "6ceba8c5789ecd5f",
        pattern: "\\.webpack\\[([^\\]]+)\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 3719usize,
        id: "0af7fb01e7da58ad",
        pattern: ":(\\d+):\\d+\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/ssr/ssrStacktrace.ts",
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
        index: 6369usize,
        id: "35222234d96e0503",
        pattern: "\\((.*):\\d+:\\d+\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/internal/server/dev.js",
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
        index: 4470usize,
        id: "ea747f83c2bd1d5c",
        pattern: "<style\\b[^>]*>([\\s\\S]*?)<\\/style>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/integrations/utils.ts",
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
        index: 13656usize,
        id: "9225f1dd6b131ff8",
        pattern: "postcss-load-config[\\\\/].*\\.d\\.ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 6753usize,
        id: "05ccf04233226ecf",
        pattern: "\\.module\\.\\w+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 233usize,
        id: "705e8f4026cc7711",
        pattern: " in goroutine \\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/client.ts",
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
        index: 3729usize,
        id: "79f7f51306ab2e4a",
        pattern: ":\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/dashboard.tsx",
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
        index: 6679usize,
        id: "9d61896403d6fe7d",
        pattern: "\\.[^/]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/checkCopyrightHeaders.mjs",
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
        index: 6677usize,
        id: "a48fff58a63e7aa8",
        pattern: "\\.[^.]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/browser/src/path.ts",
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
        index: 6675usize,
        id: "d7dc1cb35ee29a57",
        pattern: "\\.[^./\\\\]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/annotationImage.ts",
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
        index: 6771usize,
        id: "ea8bd3cd5a72f348",
        pattern: "\\.story\\.\\w+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/html-reporter/playwright/gallery/main.tsx",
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
        index: 6707usize,
        id: "f75a273a1b936a85",
        pattern: "\\.\\w+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/esbuild.ts",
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
        index: 6845usize,
        id: "ba37c816c52529f2",
        pattern: "\\/[^/]+\\.\\w+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/path.ts",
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
        index: 166usize,
        id: "654bff9ac94d8e74",
        pattern: " \\(\\d+:\\d+\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/acorn.js",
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
        index: 223usize,
        id: "6a2b68c0ffbd801c",
        pattern: " at \\d+:\\d+-\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/performance/ScopeHoistingBailoutsPlugin.js",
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
        index: 13911usize,
        id: "94efae3815ccff1e",
        pattern: "wire:[^\\s]*?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 8079usize,
        id: "27459ccff3c452ce",
        pattern: "\\n[^\\S\\n]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/printer-html.js",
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
        index: 320usize,
        id: "2fc8ef7cc1d5dd9a",
        pattern: "#.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 3345usize,
        id: "321d6b8e6d551814",
        pattern: "-.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/utils/socketConnection.ts",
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
        index: 6932usize,
        id: "41c838147cc35b80",
        pattern: "\\?.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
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
        index: 8073usize,
        id: "43ef0f0152d324bc",
        pattern: "\\n>\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/ignored.js",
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
    fn setup_native_98ea810b0fcae607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98EA810B0FCAE607,
        GROUP_NAME,
        "count_javascript_pattern_98ea810b0fcae607"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::space_run(args = (8usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::alternating(args = (10usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98ea810b0fcae607)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98ea810b0fcae607)]
    fn native_98ea810b0fcae607(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98ea810b0fcae607"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98ea810b0fcae607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98EA810B0FCAE607,
        GROUP_NAME,
        "count_rust_pattern_98ea810b0fcae607"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98ea810b0fcae607)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98ea810b0fcae607)]
    fn rust_98ea810b0fcae607(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98ea810b0fcae607"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98ea810b0fcae607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98EA810B0FCAE607,
        GROUP_NAME,
        "count_rust_pattern_98ea810b0fcae607"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98ea810b0fcae607)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98ea810b0fcae607)]
    fn reference_98ea810b0fcae607(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98ea810b0fcae607"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ff062861fecfcb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FF062861FECFCB4,
        GROUP_NAME,
        "count_javascript_w_d_8ff062861fecfcb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ff062861fecfcb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ff062861fecfcb4)]
    fn native_8ff062861fecfcb4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ff062861fecfcb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ff062861fecfcb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8FF062861FECFCB4, GROUP_NAME, "count_rust_w_d_8ff062861fecfcb4")]
    #[bench::empty(args = (0usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ff062861fecfcb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ff062861fecfcb4)]
    fn rust_8ff062861fecfcb4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ff062861fecfcb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ff062861fecfcb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FF062861FECFCB4,
        GROUP_NAME,
        "count_rust_w_d_8ff062861fecfcb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ff062861fecfcb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ff062861fecfcb4)]
    fn reference_8ff062861fecfcb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ff062861fecfcb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cba117cd89de9250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBA117CD89DE9250,
        GROUP_NAME,
        "count_rust_pattern_cba117cd89de9250"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cba117cd89de9250)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cba117cd89de9250)]
    fn rust_cba117cd89de9250(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cba117cd89de9250"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cba117cd89de9250(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBA117CD89DE9250,
        GROUP_NAME,
        "count_rust_pattern_cba117cd89de9250"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cba117cd89de9250)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cba117cd89de9250)]
    fn reference_cba117cd89de9250(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cba117cd89de9250"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5211e984f3c3999b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5211E984F3C3999B,
        GROUP_NAME,
        "count_javascript_s_5211e984f3c3999b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5211e984f3c3999b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5211e984f3c3999b)]
    fn native_5211e984f3c3999b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5211e984f3c3999b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5211e984f3c3999b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5211E984F3C3999B, GROUP_NAME, "count_rust_s_5211e984f3c3999b")]
    #[bench::empty(args = (0usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5211e984f3c3999b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5211e984f3c3999b)]
    fn rust_5211e984f3c3999b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5211e984f3c3999b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5211e984f3c3999b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5211E984F3C3999B,
        GROUP_NAME,
        "count_rust_s_5211e984f3c3999b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5211e984f3c3999b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5211e984f3c3999b)]
    fn reference_5211e984f3c3999b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5211e984f3c3999b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3f0db8b41b1ea00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3F0DB8B41B1EA00,
        GROUP_NAME,
        "count_javascript_type_a_z_w_f3f0db8b41b1ea00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3f0db8b41b1ea00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3f0db8b41b1ea00)]
    fn native_f3f0db8b41b1ea00(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3f0db8b41b1ea00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3f0db8b41b1ea00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3F0DB8B41B1EA00,
        GROUP_NAME,
        "count_rust_type_a_z_w_f3f0db8b41b1ea00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3f0db8b41b1ea00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3f0db8b41b1ea00)]
    fn rust_f3f0db8b41b1ea00(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3f0db8b41b1ea00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3f0db8b41b1ea00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3F0DB8B41B1EA00,
        GROUP_NAME,
        "count_rust_type_a_z_w_f3f0db8b41b1ea00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3f0db8b41b1ea00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3f0db8b41b1ea00)]
    fn reference_f3f0db8b41b1ea00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3f0db8b41b1ea00"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e822850685249af4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E822850685249AF4,
        GROUP_NAME,
        "count_javascript_version_d_d_d_e822850685249af4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e822850685249af4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e822850685249af4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e822850685249af4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e822850685249af4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e822850685249af4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e822850685249af4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e822850685249af4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e822850685249af4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e822850685249af4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e822850685249af4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e822850685249af4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e822850685249af4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e822850685249af4)]
    fn native_e822850685249af4(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e822850685249af4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e822850685249af4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E822850685249AF4,
        GROUP_NAME,
        "count_rust_version_d_d_d_e822850685249af4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e822850685249af4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e822850685249af4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e822850685249af4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e822850685249af4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e822850685249af4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e822850685249af4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e822850685249af4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e822850685249af4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e822850685249af4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e822850685249af4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e822850685249af4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e822850685249af4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e822850685249af4)]
    fn rust_e822850685249af4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e822850685249af4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e822850685249af4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E822850685249AF4,
        GROUP_NAME,
        "count_rust_version_d_d_d_e822850685249af4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e822850685249af4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e822850685249af4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e822850685249af4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e822850685249af4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e822850685249af4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e822850685249af4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e822850685249af4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e822850685249af4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e822850685249af4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e822850685249af4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e822850685249af4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e822850685249af4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e822850685249af4)]
    fn reference_e822850685249af4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e822850685249af4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0df931f2d555d540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DF931F2D555D540,
        GROUP_NAME,
        "count_javascript_webdriver_bidi_listening_on_0df931f2d555d540"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0df931f2d555d540)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0df931f2d555d540)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0df931f2d555d540)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0df931f2d555d540)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0df931f2d555d540)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0df931f2d555d540)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0df931f2d555d540)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0df931f2d555d540)]
    #[bench::space_run(args = (8usize), setup = setup_native_0df931f2d555d540)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0df931f2d555d540)]
    #[bench::alternating(args = (10usize), setup = setup_native_0df931f2d555d540)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0df931f2d555d540)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0df931f2d555d540)]
    fn native_0df931f2d555d540(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0df931f2d555d540"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0df931f2d555d540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DF931F2D555D540,
        GROUP_NAME,
        "count_rust_webdriver_bidi_listening_on_0df931f2d555d540"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0df931f2d555d540)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0df931f2d555d540)]
    fn rust_0df931f2d555d540(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0df931f2d555d540"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0df931f2d555d540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DF931F2D555D540,
        GROUP_NAME,
        "count_rust_webdriver_bidi_listening_on_0df931f2d555d540"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0df931f2d555d540)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0df931f2d555d540)]
    fn reference_0df931f2d555d540(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0df931f2d555d540"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f3d6670494fa65e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F3D6670494FA65E,
        GROUP_NAME,
        "count_javascript_press_to_7f3d6670494fa65e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f3d6670494fa65e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f3d6670494fa65e)]
    fn native_7f3d6670494fa65e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f3d6670494fa65e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f3d6670494fa65e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F3D6670494FA65E,
        GROUP_NAME,
        "count_rust_press_to_7f3d6670494fa65e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f3d6670494fa65e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f3d6670494fa65e)]
    fn rust_7f3d6670494fa65e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f3d6670494fa65e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f3d6670494fa65e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F3D6670494FA65E,
        GROUP_NAME,
        "count_rust_press_to_7f3d6670494fa65e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f3d6670494fa65e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f3d6670494fa65e)]
    fn reference_7f3d6670494fa65e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f3d6670494fa65e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1e06844672855c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1E06844672855C6,
        GROUP_NAME,
        "count_javascript_sync_f1e06844672855c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1e06844672855c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1e06844672855c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1e06844672855c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1e06844672855c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1e06844672855c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1e06844672855c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1e06844672855c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1e06844672855c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1e06844672855c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1e06844672855c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1e06844672855c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1e06844672855c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1e06844672855c6)]
    fn native_f1e06844672855c6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1e06844672855c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1e06844672855c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F1E06844672855C6, GROUP_NAME, "count_rust_sync_f1e06844672855c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1e06844672855c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1e06844672855c6)]
    fn rust_f1e06844672855c6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1e06844672855c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1e06844672855c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1E06844672855C6,
        GROUP_NAME,
        "count_rust_sync_f1e06844672855c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1e06844672855c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1e06844672855c6)]
    fn reference_f1e06844672855c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1e06844672855c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68456cf5863a9df4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68456CF5863A9DF4, GROUP_NAME, "count_rust_js_68456cf5863a9df4")]
    #[bench::empty(args = (0usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68456cf5863a9df4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68456cf5863a9df4)]
    fn rust_68456cf5863a9df4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68456cf5863a9df4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68456cf5863a9df4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68456CF5863A9DF4,
        GROUP_NAME,
        "count_rust_js_68456cf5863a9df4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68456cf5863a9df4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68456cf5863a9df4)]
    fn reference_68456cf5863a9df4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68456cf5863a9df4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ceba8c5789ecd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CEBA8C5789ECD5F,
        GROUP_NAME,
        "count_rust_webpack_6ceba8c5789ecd5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ceba8c5789ecd5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ceba8c5789ecd5f)]
    fn rust_6ceba8c5789ecd5f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ceba8c5789ecd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ceba8c5789ecd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CEBA8C5789ECD5F,
        GROUP_NAME,
        "count_rust_webpack_6ceba8c5789ecd5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ceba8c5789ecd5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ceba8c5789ecd5f)]
    fn reference_6ceba8c5789ecd5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ceba8c5789ecd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0af7fb01e7da58ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AF7FB01E7DA58AD,
        GROUP_NAME,
        "count_javascript_d_d_0af7fb01e7da58ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0af7fb01e7da58ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0af7fb01e7da58ad)]
    fn native_0af7fb01e7da58ad(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0af7fb01e7da58ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0af7fb01e7da58ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0AF7FB01E7DA58AD, GROUP_NAME, "count_rust_d_d_0af7fb01e7da58ad")]
    #[bench::empty(args = (0usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0af7fb01e7da58ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0af7fb01e7da58ad)]
    fn rust_0af7fb01e7da58ad(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0af7fb01e7da58ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0af7fb01e7da58ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AF7FB01E7DA58AD,
        GROUP_NAME,
        "count_rust_d_d_0af7fb01e7da58ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0af7fb01e7da58ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0af7fb01e7da58ad)]
    fn reference_0af7fb01e7da58ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0af7fb01e7da58ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35222234d96e0503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35222234D96E0503,
        GROUP_NAME,
        "count_javascript_d_d_35222234d96e0503"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35222234d96e0503)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35222234d96e0503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35222234d96e0503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35222234d96e0503)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35222234d96e0503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35222234d96e0503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35222234d96e0503)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35222234d96e0503)]
    #[bench::space_run(args = (8usize), setup = setup_native_35222234d96e0503)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35222234d96e0503)]
    #[bench::alternating(args = (10usize), setup = setup_native_35222234d96e0503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35222234d96e0503)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35222234d96e0503)]
    fn native_35222234d96e0503(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35222234d96e0503"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35222234d96e0503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_35222234D96E0503, GROUP_NAME, "count_rust_d_d_35222234d96e0503")]
    #[bench::empty(args = (0usize), setup = setup_rust_35222234d96e0503)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35222234d96e0503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35222234d96e0503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35222234d96e0503)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35222234d96e0503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35222234d96e0503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35222234d96e0503)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35222234d96e0503)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35222234d96e0503)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35222234d96e0503)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35222234d96e0503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35222234d96e0503)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35222234d96e0503)]
    fn rust_35222234d96e0503(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35222234d96e0503"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35222234d96e0503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35222234D96E0503,
        GROUP_NAME,
        "count_rust_d_d_35222234d96e0503"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35222234d96e0503)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35222234d96e0503)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35222234d96e0503)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35222234d96e0503)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35222234d96e0503)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35222234d96e0503)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35222234d96e0503)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35222234d96e0503)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35222234d96e0503)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35222234d96e0503)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35222234d96e0503)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35222234d96e0503)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35222234d96e0503)]
    fn reference_35222234d96e0503(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35222234d96e0503"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea747f83c2bd1d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA747F83C2BD1D5C,
        GROUP_NAME,
        "count_javascript_style_b_s_s_ea747f83c2bd1d5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea747f83c2bd1d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea747f83c2bd1d5c)]
    fn native_ea747f83c2bd1d5c(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea747f83c2bd1d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea747f83c2bd1d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA747F83C2BD1D5C,
        GROUP_NAME,
        "count_rust_style_b_s_s_ea747f83c2bd1d5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea747f83c2bd1d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea747f83c2bd1d5c)]
    fn rust_ea747f83c2bd1d5c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea747f83c2bd1d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea747f83c2bd1d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA747F83C2BD1D5C,
        GROUP_NAME,
        "count_rust_style_b_s_s_ea747f83c2bd1d5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea747f83c2bd1d5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea747f83c2bd1d5c)]
    fn reference_ea747f83c2bd1d5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea747f83c2bd1d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9225f1dd6b131ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9225F1DD6B131FF8,
        GROUP_NAME,
        "count_javascript_postcss_load_config_d_9225f1dd6b131ff8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::space_run(args = (8usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::alternating(args = (10usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9225f1dd6b131ff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9225f1dd6b131ff8)]
    fn native_9225f1dd6b131ff8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9225f1dd6b131ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9225f1dd6b131ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9225F1DD6B131FF8,
        GROUP_NAME,
        "count_rust_postcss_load_config_d_9225f1dd6b131ff8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9225f1dd6b131ff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9225f1dd6b131ff8)]
    fn rust_9225f1dd6b131ff8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9225f1dd6b131ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9225f1dd6b131ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9225F1DD6B131FF8,
        GROUP_NAME,
        "count_rust_postcss_load_config_d_9225f1dd6b131ff8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9225f1dd6b131ff8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9225f1dd6b131ff8)]
    fn reference_9225f1dd6b131ff8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9225f1dd6b131ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05ccf04233226ecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05CCF04233226ECF,
        GROUP_NAME,
        "count_javascript_module_w_05ccf04233226ecf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::space_run(args = (8usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::alternating(args = (10usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05ccf04233226ecf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05ccf04233226ecf)]
    fn native_05ccf04233226ecf(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05ccf04233226ecf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05ccf04233226ecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05CCF04233226ECF,
        GROUP_NAME,
        "count_rust_module_w_05ccf04233226ecf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05ccf04233226ecf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05ccf04233226ecf)]
    fn rust_05ccf04233226ecf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05ccf04233226ecf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05ccf04233226ecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05CCF04233226ECF,
        GROUP_NAME,
        "count_rust_module_w_05ccf04233226ecf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05ccf04233226ecf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05ccf04233226ecf)]
    fn reference_05ccf04233226ecf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05ccf04233226ecf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_705e8f4026cc7711(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_705E8F4026CC7711,
        GROUP_NAME,
        "count_javascript_in_goroutine_d_705e8f4026cc7711"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::zero_run(args = (7usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::space_run(args = (8usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::newline_run(args = (9usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::alternating(args = (10usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_705e8f4026cc7711)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_705e8f4026cc7711)]
    fn native_705e8f4026cc7711(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_705e8f4026cc7711"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_705e8f4026cc7711(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_705E8F4026CC7711,
        GROUP_NAME,
        "count_rust_in_goroutine_d_705e8f4026cc7711"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::space_run(args = (8usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::alternating(args = (10usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_705e8f4026cc7711)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_705e8f4026cc7711)]
    fn rust_705e8f4026cc7711(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_705e8f4026cc7711"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_705e8f4026cc7711(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_705E8F4026CC7711,
        GROUP_NAME,
        "count_rust_in_goroutine_d_705e8f4026cc7711"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_705e8f4026cc7711)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_705e8f4026cc7711)]
    fn reference_705e8f4026cc7711(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_705e8f4026cc7711"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79f7f51306ab2e4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79F7F51306AB2E4A,
        GROUP_NAME,
        "count_javascript_d_79f7f51306ab2e4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79f7f51306ab2e4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79f7f51306ab2e4a)]
    fn native_79f7f51306ab2e4a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79f7f51306ab2e4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79f7f51306ab2e4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79F7F51306AB2E4A, GROUP_NAME, "count_rust_d_79f7f51306ab2e4a")]
    #[bench::empty(args = (0usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79f7f51306ab2e4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79f7f51306ab2e4a)]
    fn rust_79f7f51306ab2e4a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79f7f51306ab2e4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79f7f51306ab2e4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79F7F51306AB2E4A,
        GROUP_NAME,
        "count_rust_d_79f7f51306ab2e4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79f7f51306ab2e4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79f7f51306ab2e4a)]
    fn reference_79f7f51306ab2e4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79f7f51306ab2e4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d61896403d6fe7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D61896403D6FE7D,
        GROUP_NAME,
        "count_rust_pattern_9d61896403d6fe7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d61896403d6fe7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d61896403d6fe7d)]
    fn rust_9d61896403d6fe7d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d61896403d6fe7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d61896403d6fe7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D61896403D6FE7D,
        GROUP_NAME,
        "count_rust_pattern_9d61896403d6fe7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d61896403d6fe7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d61896403d6fe7d)]
    fn reference_9d61896403d6fe7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d61896403d6fe7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a48fff58a63e7aa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A48FFF58A63E7AA8,
        GROUP_NAME,
        "count_rust_pattern_a48fff58a63e7aa8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a48fff58a63e7aa8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a48fff58a63e7aa8)]
    fn rust_a48fff58a63e7aa8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a48fff58a63e7aa8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a48fff58a63e7aa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A48FFF58A63E7AA8,
        GROUP_NAME,
        "count_rust_pattern_a48fff58a63e7aa8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a48fff58a63e7aa8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a48fff58a63e7aa8)]
    fn reference_a48fff58a63e7aa8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a48fff58a63e7aa8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7dc1cb35ee29a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7DC1CB35EE29A57,
        GROUP_NAME,
        "count_rust_pattern_d7dc1cb35ee29a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7dc1cb35ee29a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7dc1cb35ee29a57)]
    fn rust_d7dc1cb35ee29a57(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7dc1cb35ee29a57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7dc1cb35ee29a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7DC1CB35EE29A57,
        GROUP_NAME,
        "count_rust_pattern_d7dc1cb35ee29a57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7dc1cb35ee29a57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7dc1cb35ee29a57)]
    fn reference_d7dc1cb35ee29a57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7dc1cb35ee29a57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea8bd3cd5a72f348(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA8BD3CD5A72F348,
        GROUP_NAME,
        "count_javascript_story_w_ea8bd3cd5a72f348"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea8bd3cd5a72f348)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea8bd3cd5a72f348)]
    fn native_ea8bd3cd5a72f348(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea8bd3cd5a72f348"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea8bd3cd5a72f348(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA8BD3CD5A72F348,
        GROUP_NAME,
        "count_rust_story_w_ea8bd3cd5a72f348"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea8bd3cd5a72f348)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea8bd3cd5a72f348)]
    fn rust_ea8bd3cd5a72f348(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea8bd3cd5a72f348"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea8bd3cd5a72f348(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA8BD3CD5A72F348,
        GROUP_NAME,
        "count_rust_story_w_ea8bd3cd5a72f348"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea8bd3cd5a72f348)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea8bd3cd5a72f348)]
    fn reference_ea8bd3cd5a72f348(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea8bd3cd5a72f348"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f75a273a1b936a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F75A273A1B936A85,
        GROUP_NAME,
        "count_javascript_w_f75a273a1b936a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::space_run(args = (8usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::alternating(args = (10usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f75a273a1b936a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f75a273a1b936a85)]
    fn native_f75a273a1b936a85(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f75a273a1b936a85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f75a273a1b936a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F75A273A1B936A85, GROUP_NAME, "count_rust_w_f75a273a1b936a85")]
    #[bench::empty(args = (0usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f75a273a1b936a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f75a273a1b936a85)]
    fn rust_f75a273a1b936a85(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f75a273a1b936a85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f75a273a1b936a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F75A273A1B936A85,
        GROUP_NAME,
        "count_rust_w_f75a273a1b936a85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f75a273a1b936a85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f75a273a1b936a85)]
    fn reference_f75a273a1b936a85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f75a273a1b936a85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba37c816c52529f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA37C816C52529F2,
        GROUP_NAME,
        "count_javascript_w_ba37c816c52529f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba37c816c52529f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba37c816c52529f2)]
    fn native_ba37c816c52529f2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba37c816c52529f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba37c816c52529f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA37C816C52529F2, GROUP_NAME, "count_rust_w_ba37c816c52529f2")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba37c816c52529f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba37c816c52529f2)]
    fn rust_ba37c816c52529f2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba37c816c52529f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba37c816c52529f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA37C816C52529F2,
        GROUP_NAME,
        "count_rust_w_ba37c816c52529f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba37c816c52529f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba37c816c52529f2)]
    fn reference_ba37c816c52529f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba37c816c52529f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_654bff9ac94d8e74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_654BFF9AC94D8E74,
        GROUP_NAME,
        "count_javascript_d_d_654bff9ac94d8e74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::space_run(args = (8usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::alternating(args = (10usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_654bff9ac94d8e74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_654bff9ac94d8e74)]
    fn native_654bff9ac94d8e74(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_654bff9ac94d8e74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_654bff9ac94d8e74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_654BFF9AC94D8E74, GROUP_NAME, "count_rust_d_d_654bff9ac94d8e74")]
    #[bench::empty(args = (0usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_654bff9ac94d8e74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_654bff9ac94d8e74)]
    fn rust_654bff9ac94d8e74(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_654bff9ac94d8e74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_654bff9ac94d8e74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_654BFF9AC94D8E74,
        GROUP_NAME,
        "count_rust_d_d_654bff9ac94d8e74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_654bff9ac94d8e74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_654bff9ac94d8e74)]
    fn reference_654bff9ac94d8e74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_654bff9ac94d8e74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a2b68c0ffbd801c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A2B68C0FFBD801C,
        GROUP_NAME,
        "count_javascript_at_d_d_d_6a2b68c0ffbd801c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a2b68c0ffbd801c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a2b68c0ffbd801c)]
    fn native_6a2b68c0ffbd801c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a2b68c0ffbd801c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a2b68c0ffbd801c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A2B68C0FFBD801C,
        GROUP_NAME,
        "count_rust_at_d_d_d_6a2b68c0ffbd801c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a2b68c0ffbd801c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a2b68c0ffbd801c)]
    fn rust_6a2b68c0ffbd801c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a2b68c0ffbd801c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a2b68c0ffbd801c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A2B68C0FFBD801C,
        GROUP_NAME,
        "count_rust_at_d_d_d_6a2b68c0ffbd801c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a2b68c0ffbd801c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a2b68c0ffbd801c)]
    fn reference_6a2b68c0ffbd801c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a2b68c0ffbd801c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94efae3815ccff1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94EFAE3815CCFF1E,
        GROUP_NAME,
        "count_javascript_wire_s_94efae3815ccff1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94efae3815ccff1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94efae3815ccff1e)]
    fn native_94efae3815ccff1e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94efae3815ccff1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94efae3815ccff1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94EFAE3815CCFF1E,
        GROUP_NAME,
        "count_rust_wire_s_94efae3815ccff1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94efae3815ccff1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94efae3815ccff1e)]
    fn rust_94efae3815ccff1e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94efae3815ccff1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94efae3815ccff1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94EFAE3815CCFF1E,
        GROUP_NAME,
        "count_rust_wire_s_94efae3815ccff1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94efae3815ccff1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94efae3815ccff1e)]
    fn reference_94efae3815ccff1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94efae3815ccff1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27459ccff3c452ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27459CCFF3C452CE,
        GROUP_NAME,
        "count_javascript_n_s_n_27459ccff3c452ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27459ccff3c452ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27459ccff3c452ce)]
    fn native_27459ccff3c452ce(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27459ccff3c452ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27459ccff3c452ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_27459CCFF3C452CE, GROUP_NAME, "count_rust_n_s_n_27459ccff3c452ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27459ccff3c452ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27459ccff3c452ce)]
    fn rust_27459ccff3c452ce(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27459ccff3c452ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27459ccff3c452ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27459CCFF3C452CE,
        GROUP_NAME,
        "count_rust_n_s_n_27459ccff3c452ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27459ccff3c452ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27459ccff3c452ce)]
    fn reference_27459ccff3c452ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27459ccff3c452ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fc8ef7cc1d5dd9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FC8EF7CC1D5DD9A,
        GROUP_NAME,
        "count_javascript_pattern_2fc8ef7cc1d5dd9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fc8ef7cc1d5dd9a)]
    fn native_2fc8ef7cc1d5dd9a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fc8ef7cc1d5dd9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fc8ef7cc1d5dd9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FC8EF7CC1D5DD9A,
        GROUP_NAME,
        "count_rust_pattern_2fc8ef7cc1d5dd9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fc8ef7cc1d5dd9a)]
    fn rust_2fc8ef7cc1d5dd9a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fc8ef7cc1d5dd9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fc8ef7cc1d5dd9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FC8EF7CC1D5DD9A,
        GROUP_NAME,
        "count_rust_pattern_2fc8ef7cc1d5dd9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fc8ef7cc1d5dd9a)]
    fn reference_2fc8ef7cc1d5dd9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fc8ef7cc1d5dd9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_321d6b8e6d551814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_321D6B8E6D551814,
        GROUP_NAME,
        "count_javascript_pattern_321d6b8e6d551814"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::zero_run(args = (7usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::space_run(args = (8usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::newline_run(args = (9usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::alternating(args = (10usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_321d6b8e6d551814)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_321d6b8e6d551814)]
    fn native_321d6b8e6d551814(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_321d6b8e6d551814"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_321d6b8e6d551814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_321D6B8E6D551814,
        GROUP_NAME,
        "count_rust_pattern_321d6b8e6d551814"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::space_run(args = (8usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::alternating(args = (10usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_321d6b8e6d551814)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_321d6b8e6d551814)]
    fn rust_321d6b8e6d551814(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_321d6b8e6d551814"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_321d6b8e6d551814(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_321D6B8E6D551814,
        GROUP_NAME,
        "count_rust_pattern_321d6b8e6d551814"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_321d6b8e6d551814)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_321d6b8e6d551814)]
    fn reference_321d6b8e6d551814(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_321d6b8e6d551814"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41c838147cc35b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41C838147CC35B80,
        GROUP_NAME,
        "count_javascript_pattern_41c838147cc35b80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41c838147cc35b80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41c838147cc35b80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41c838147cc35b80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41c838147cc35b80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41c838147cc35b80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41c838147cc35b80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41c838147cc35b80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41c838147cc35b80)]
    #[bench::space_run(args = (8usize), setup = setup_native_41c838147cc35b80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41c838147cc35b80)]
    #[bench::alternating(args = (10usize), setup = setup_native_41c838147cc35b80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41c838147cc35b80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41c838147cc35b80)]
    fn native_41c838147cc35b80(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41c838147cc35b80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41c838147cc35b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41C838147CC35B80,
        GROUP_NAME,
        "count_rust_pattern_41c838147cc35b80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41c838147cc35b80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41c838147cc35b80)]
    fn rust_41c838147cc35b80(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41c838147cc35b80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41c838147cc35b80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41C838147CC35B80,
        GROUP_NAME,
        "count_rust_pattern_41c838147cc35b80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41c838147cc35b80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41c838147cc35b80)]
    fn reference_41c838147cc35b80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41c838147cc35b80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43ef0f0152d324bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43EF0F0152D324BC,
        GROUP_NAME,
        "count_javascript_n_s_43ef0f0152d324bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43ef0f0152d324bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43ef0f0152d324bc)]
    fn native_43ef0f0152d324bc(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43ef0f0152d324bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43ef0f0152d324bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_43EF0F0152D324BC, GROUP_NAME, "count_rust_n_s_43ef0f0152d324bc")]
    #[bench::empty(args = (0usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43ef0f0152d324bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43ef0f0152d324bc)]
    fn rust_43ef0f0152d324bc(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43ef0f0152d324bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43ef0f0152d324bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43EF0F0152D324BC,
        GROUP_NAME,
        "count_rust_n_s_43ef0f0152d324bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43ef0f0152d324bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43ef0f0152d324bc)]
    fn reference_43ef0f0152d324bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43ef0f0152d324bc"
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
                criterion::BenchmarkId::new(NATIVE_98EA810B0FCAE607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98ea810b0fcae607(regime);
                    bencher.iter(|| native_98ea810b0fcae607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98EA810B0FCAE607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98ea810b0fcae607(regime);
                    bencher.iter(|| rust_98ea810b0fcae607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98EA810B0FCAE607.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98ea810b0fcae607(regime);
                    bencher.iter(|| reference_98ea810b0fcae607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FF062861FECFCB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ff062861fecfcb4(regime);
                    bencher.iter(|| native_8ff062861fecfcb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FF062861FECFCB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ff062861fecfcb4(regime);
                    bencher.iter(|| rust_8ff062861fecfcb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FF062861FECFCB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ff062861fecfcb4(regime);
                    bencher.iter(|| reference_8ff062861fecfcb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBA117CD89DE9250.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cba117cd89de9250(regime);
                    bencher.iter(|| rust_cba117cd89de9250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBA117CD89DE9250.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cba117cd89de9250(regime);
                    bencher.iter(|| reference_cba117cd89de9250(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5211E984F3C3999B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5211e984f3c3999b(regime);
                    bencher.iter(|| native_5211e984f3c3999b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5211E984F3C3999B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5211e984f3c3999b(regime);
                    bencher.iter(|| rust_5211e984f3c3999b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5211E984F3C3999B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5211e984f3c3999b(regime);
                    bencher.iter(|| reference_5211e984f3c3999b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3F0DB8B41B1EA00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3f0db8b41b1ea00(regime);
                    bencher.iter(|| native_f3f0db8b41b1ea00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3F0DB8B41B1EA00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3f0db8b41b1ea00(regime);
                    bencher.iter(|| rust_f3f0db8b41b1ea00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3F0DB8B41B1EA00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3f0db8b41b1ea00(regime);
                    bencher.iter(|| reference_f3f0db8b41b1ea00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E822850685249AF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e822850685249af4(regime);
                    bencher.iter(|| native_e822850685249af4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E822850685249AF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e822850685249af4(regime);
                    bencher.iter(|| rust_e822850685249af4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E822850685249AF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e822850685249af4(regime);
                    bencher.iter(|| reference_e822850685249af4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DF931F2D555D540.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0df931f2d555d540(regime);
                    bencher.iter(|| native_0df931f2d555d540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DF931F2D555D540.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0df931f2d555d540(regime);
                    bencher.iter(|| rust_0df931f2d555d540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DF931F2D555D540.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0df931f2d555d540(regime);
                    bencher.iter(|| reference_0df931f2d555d540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F3D6670494FA65E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f3d6670494fa65e(regime);
                    bencher.iter(|| native_7f3d6670494fa65e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F3D6670494FA65E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f3d6670494fa65e(regime);
                    bencher.iter(|| rust_7f3d6670494fa65e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F3D6670494FA65E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f3d6670494fa65e(regime);
                    bencher.iter(|| reference_7f3d6670494fa65e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1E06844672855C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1e06844672855c6(regime);
                    bencher.iter(|| native_f1e06844672855c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1E06844672855C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1e06844672855c6(regime);
                    bencher.iter(|| rust_f1e06844672855c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1E06844672855C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1e06844672855c6(regime);
                    bencher.iter(|| reference_f1e06844672855c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68456CF5863A9DF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68456cf5863a9df4(regime);
                    bencher.iter(|| rust_68456cf5863a9df4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68456CF5863A9DF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68456cf5863a9df4(regime);
                    bencher.iter(|| reference_68456cf5863a9df4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CEBA8C5789ECD5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ceba8c5789ecd5f(regime);
                    bencher.iter(|| rust_6ceba8c5789ecd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CEBA8C5789ECD5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ceba8c5789ecd5f(regime);
                    bencher.iter(|| reference_6ceba8c5789ecd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AF7FB01E7DA58AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0af7fb01e7da58ad(regime);
                    bencher.iter(|| native_0af7fb01e7da58ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AF7FB01E7DA58AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0af7fb01e7da58ad(regime);
                    bencher.iter(|| rust_0af7fb01e7da58ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AF7FB01E7DA58AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0af7fb01e7da58ad(regime);
                    bencher.iter(|| reference_0af7fb01e7da58ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35222234D96E0503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35222234d96e0503(regime);
                    bencher.iter(|| native_35222234d96e0503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35222234D96E0503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35222234d96e0503(regime);
                    bencher.iter(|| rust_35222234d96e0503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35222234D96E0503.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35222234d96e0503(regime);
                    bencher.iter(|| reference_35222234d96e0503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA747F83C2BD1D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea747f83c2bd1d5c(regime);
                    bencher.iter(|| native_ea747f83c2bd1d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA747F83C2BD1D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea747f83c2bd1d5c(regime);
                    bencher.iter(|| rust_ea747f83c2bd1d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA747F83C2BD1D5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea747f83c2bd1d5c(regime);
                    bencher.iter(|| reference_ea747f83c2bd1d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9225F1DD6B131FF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9225f1dd6b131ff8(regime);
                    bencher.iter(|| native_9225f1dd6b131ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9225F1DD6B131FF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9225f1dd6b131ff8(regime);
                    bencher.iter(|| rust_9225f1dd6b131ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9225F1DD6B131FF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9225f1dd6b131ff8(regime);
                    bencher.iter(|| reference_9225f1dd6b131ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05CCF04233226ECF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05ccf04233226ecf(regime);
                    bencher.iter(|| native_05ccf04233226ecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05CCF04233226ECF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05ccf04233226ecf(regime);
                    bencher.iter(|| rust_05ccf04233226ecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05CCF04233226ECF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05ccf04233226ecf(regime);
                    bencher.iter(|| reference_05ccf04233226ecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_705E8F4026CC7711.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_705e8f4026cc7711(regime);
                    bencher.iter(|| native_705e8f4026cc7711(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_705E8F4026CC7711.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_705e8f4026cc7711(regime);
                    bencher.iter(|| rust_705e8f4026cc7711(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_705E8F4026CC7711.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_705e8f4026cc7711(regime);
                    bencher.iter(|| reference_705e8f4026cc7711(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79F7F51306AB2E4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79f7f51306ab2e4a(regime);
                    bencher.iter(|| native_79f7f51306ab2e4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79F7F51306AB2E4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79f7f51306ab2e4a(regime);
                    bencher.iter(|| rust_79f7f51306ab2e4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79F7F51306AB2E4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79f7f51306ab2e4a(regime);
                    bencher.iter(|| reference_79f7f51306ab2e4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D61896403D6FE7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d61896403d6fe7d(regime);
                    bencher.iter(|| rust_9d61896403d6fe7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D61896403D6FE7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d61896403d6fe7d(regime);
                    bencher.iter(|| reference_9d61896403d6fe7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A48FFF58A63E7AA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a48fff58a63e7aa8(regime);
                    bencher.iter(|| rust_a48fff58a63e7aa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A48FFF58A63E7AA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a48fff58a63e7aa8(regime);
                    bencher.iter(|| reference_a48fff58a63e7aa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7DC1CB35EE29A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7dc1cb35ee29a57(regime);
                    bencher.iter(|| rust_d7dc1cb35ee29a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7DC1CB35EE29A57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7dc1cb35ee29a57(regime);
                    bencher.iter(|| reference_d7dc1cb35ee29a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA8BD3CD5A72F348.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea8bd3cd5a72f348(regime);
                    bencher.iter(|| native_ea8bd3cd5a72f348(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA8BD3CD5A72F348.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea8bd3cd5a72f348(regime);
                    bencher.iter(|| rust_ea8bd3cd5a72f348(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA8BD3CD5A72F348.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea8bd3cd5a72f348(regime);
                    bencher.iter(|| reference_ea8bd3cd5a72f348(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F75A273A1B936A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f75a273a1b936a85(regime);
                    bencher.iter(|| native_f75a273a1b936a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F75A273A1B936A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f75a273a1b936a85(regime);
                    bencher.iter(|| rust_f75a273a1b936a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F75A273A1B936A85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f75a273a1b936a85(regime);
                    bencher.iter(|| reference_f75a273a1b936a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA37C816C52529F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba37c816c52529f2(regime);
                    bencher.iter(|| native_ba37c816c52529f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA37C816C52529F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba37c816c52529f2(regime);
                    bencher.iter(|| rust_ba37c816c52529f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA37C816C52529F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba37c816c52529f2(regime);
                    bencher.iter(|| reference_ba37c816c52529f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_654BFF9AC94D8E74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_654bff9ac94d8e74(regime);
                    bencher.iter(|| native_654bff9ac94d8e74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_654BFF9AC94D8E74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_654bff9ac94d8e74(regime);
                    bencher.iter(|| rust_654bff9ac94d8e74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_654BFF9AC94D8E74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_654bff9ac94d8e74(regime);
                    bencher.iter(|| reference_654bff9ac94d8e74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A2B68C0FFBD801C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a2b68c0ffbd801c(regime);
                    bencher.iter(|| native_6a2b68c0ffbd801c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A2B68C0FFBD801C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a2b68c0ffbd801c(regime);
                    bencher.iter(|| rust_6a2b68c0ffbd801c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A2B68C0FFBD801C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a2b68c0ffbd801c(regime);
                    bencher.iter(|| reference_6a2b68c0ffbd801c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94EFAE3815CCFF1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94efae3815ccff1e(regime);
                    bencher.iter(|| native_94efae3815ccff1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94EFAE3815CCFF1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94efae3815ccff1e(regime);
                    bencher.iter(|| rust_94efae3815ccff1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94EFAE3815CCFF1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94efae3815ccff1e(regime);
                    bencher.iter(|| reference_94efae3815ccff1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27459CCFF3C452CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27459ccff3c452ce(regime);
                    bencher.iter(|| native_27459ccff3c452ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27459CCFF3C452CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27459ccff3c452ce(regime);
                    bencher.iter(|| rust_27459ccff3c452ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27459CCFF3C452CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27459ccff3c452ce(regime);
                    bencher.iter(|| reference_27459ccff3c452ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FC8EF7CC1D5DD9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fc8ef7cc1d5dd9a(regime);
                    bencher.iter(|| native_2fc8ef7cc1d5dd9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FC8EF7CC1D5DD9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fc8ef7cc1d5dd9a(regime);
                    bencher.iter(|| rust_2fc8ef7cc1d5dd9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FC8EF7CC1D5DD9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fc8ef7cc1d5dd9a(regime);
                    bencher.iter(|| reference_2fc8ef7cc1d5dd9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_321D6B8E6D551814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_321d6b8e6d551814(regime);
                    bencher.iter(|| native_321d6b8e6d551814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_321D6B8E6D551814.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_321d6b8e6d551814(regime);
                    bencher.iter(|| rust_321d6b8e6d551814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_321D6B8E6D551814.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_321d6b8e6d551814(regime);
                    bencher.iter(|| reference_321d6b8e6d551814(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41C838147CC35B80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41c838147cc35b80(regime);
                    bencher.iter(|| native_41c838147cc35b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41C838147CC35B80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41c838147cc35b80(regime);
                    bencher.iter(|| rust_41c838147cc35b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41C838147CC35B80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41c838147cc35b80(regime);
                    bencher.iter(|| reference_41c838147cc35b80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43EF0F0152D324BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43ef0f0152d324bc(regime);
                    bencher.iter(|| native_43ef0f0152d324bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43EF0F0152D324BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43ef0f0152d324bc(regime);
                    bencher.iter(|| rust_43ef0f0152d324bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43EF0F0152D324BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43ef0f0152d324bc(regime);
                    bencher.iter(|| reference_43ef0f0152d324bc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_98EA810B0FCAE607 , RUST_98EA810B0FCAE607 , REFERENCE_98EA810B0FCAE607 , NATIVE_8FF062861FECFCB4 , RUST_8FF062861FECFCB4 , REFERENCE_8FF062861FECFCB4 , RUST_CBA117CD89DE9250 , REFERENCE_CBA117CD89DE9250 , NATIVE_5211E984F3C3999B , RUST_5211E984F3C3999B , REFERENCE_5211E984F3C3999B , NATIVE_F3F0DB8B41B1EA00 , RUST_F3F0DB8B41B1EA00 , REFERENCE_F3F0DB8B41B1EA00 , NATIVE_E822850685249AF4 , RUST_E822850685249AF4 , REFERENCE_E822850685249AF4 , NATIVE_0DF931F2D555D540 , RUST_0DF931F2D555D540 , REFERENCE_0DF931F2D555D540 , NATIVE_7F3D6670494FA65E , RUST_7F3D6670494FA65E , REFERENCE_7F3D6670494FA65E , NATIVE_F1E06844672855C6 , RUST_F1E06844672855C6 , REFERENCE_F1E06844672855C6 , RUST_68456CF5863A9DF4 , REFERENCE_68456CF5863A9DF4 , RUST_6CEBA8C5789ECD5F , REFERENCE_6CEBA8C5789ECD5F , NATIVE_0AF7FB01E7DA58AD , RUST_0AF7FB01E7DA58AD , REFERENCE_0AF7FB01E7DA58AD , NATIVE_35222234D96E0503 , RUST_35222234D96E0503 , REFERENCE_35222234D96E0503 , NATIVE_EA747F83C2BD1D5C , RUST_EA747F83C2BD1D5C , REFERENCE_EA747F83C2BD1D5C , NATIVE_9225F1DD6B131FF8 , RUST_9225F1DD6B131FF8 , REFERENCE_9225F1DD6B131FF8 , NATIVE_05CCF04233226ECF , RUST_05CCF04233226ECF , REFERENCE_05CCF04233226ECF , NATIVE_705E8F4026CC7711 , RUST_705E8F4026CC7711 , REFERENCE_705E8F4026CC7711 , NATIVE_79F7F51306AB2E4A , RUST_79F7F51306AB2E4A , REFERENCE_79F7F51306AB2E4A , RUST_9D61896403D6FE7D , REFERENCE_9D61896403D6FE7D , RUST_A48FFF58A63E7AA8 , REFERENCE_A48FFF58A63E7AA8 , RUST_D7DC1CB35EE29A57 , REFERENCE_D7DC1CB35EE29A57 , NATIVE_EA8BD3CD5A72F348 , RUST_EA8BD3CD5A72F348 , REFERENCE_EA8BD3CD5A72F348 , NATIVE_F75A273A1B936A85 , RUST_F75A273A1B936A85 , REFERENCE_F75A273A1B936A85 , NATIVE_BA37C816C52529F2 , RUST_BA37C816C52529F2 , REFERENCE_BA37C816C52529F2 , NATIVE_654BFF9AC94D8E74 , RUST_654BFF9AC94D8E74 , REFERENCE_654BFF9AC94D8E74 , NATIVE_6A2B68C0FFBD801C , RUST_6A2B68C0FFBD801C , REFERENCE_6A2B68C0FFBD801C , NATIVE_94EFAE3815CCFF1E , RUST_94EFAE3815CCFF1E , REFERENCE_94EFAE3815CCFF1E , NATIVE_27459CCFF3C452CE , RUST_27459CCFF3C452CE , REFERENCE_27459CCFF3C452CE , NATIVE_2FC8EF7CC1D5DD9A , RUST_2FC8EF7CC1D5DD9A , REFERENCE_2FC8EF7CC1D5DD9A , NATIVE_321D6B8E6D551814 , RUST_321D6B8E6D551814 , REFERENCE_321D6B8E6D551814 , NATIVE_41C838147CC35B80 , RUST_41C838147CC35B80 , REFERENCE_41C838147CC35B80 , NATIVE_43EF0F0152D324BC , RUST_43EF0F0152D324BC , REFERENCE_43EF0F0152D324BC] , } , } ,);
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
