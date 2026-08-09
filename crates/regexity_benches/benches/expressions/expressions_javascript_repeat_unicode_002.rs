//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_002";
regexity::regex!(Native0, "~{2}([^~]+)~{2}", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "~{2}([^~]+)~{2}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "_{2}([^_]+)_{2}", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "_{2}([^_]+)_{2}", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ".*[/\\\\]([^/\\\\]+)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ".*[/\\\\]([^/\\\\]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ".*[/\\\\](.*)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ".*[/\\\\](.*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\s*[,|]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\s*[,|]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\s*\\*+\\/\\s*", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\s*\\*+\\/\\s*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s*\\t*,\\s*\\t*", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s*\\t*,\\s*\\t*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\s*!default", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\s*!default", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\s*!global", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\s*!global", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\s*>", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s*>", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s*}", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s*}", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^:]*:", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^:]*:", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\s*\\*", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\s*\\*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\s*--experimental-loader\\s+\\S*\\.pnp\\.loader\\.mjs\\s*",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\s*--experimental-loader\\s+\\S*\\.pnp\\.loader\\.mjs\\s*",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\s*--require\\s+\\S*\\.pnp\\.c?js\\s*",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\s*--require\\s+\\S*\\.pnp\\.c?js\\s*",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\s*\\/\\*+\\s*", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\s*\\/\\*+\\s*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[\\s\\n]*\\/\\*![\\s\\S]*?\\*\\/[\\s\\n]*",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "[\\s\\n]*\\/\\*![\\s\\S]*?\\*\\/[\\s\\n]*",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s*>\\s*", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s*>\\s*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\s*\\|\\s*", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\s*\\|\\s*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\s*,\\s*", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\s*,\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\s*\\|\\|\\s*", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\s*\\|\\|\\s*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "[^\\n]*node:internal\\/[^\\n]*\\n?",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^\\n]*node:internal\\/[^\\n]*\\n?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^ ]* [^ ]* (.*)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^ ]* [^ ]* (.*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\s*!\\s*important", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\s*!\\s*important", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\s*\\/\\s*<alpha-value>", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\s*\\/\\s*<alpha-value>", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\s*\\* ?", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\s*\\* ?", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "[$@]?[_a-z\\u0080-\\uFFFF][\\w\\u0080-\\uFFFF-]*",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "[$@]?[_a-z\\u0080-\\uFFFF][\\w\\u0080-\\uFFFF-]*",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[iu]?vec\\d", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[iu]?vec\\d", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "-?[^\\p{Uppercase_Letter}\\p{Lowercase_Letter}\\d]+",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "-?[^\\p{Uppercase_Letter}\\p{Lowercase_Letter}\\d]+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "-?\\d", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "-?\\d", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[-_\\s]([a-z\\d])(\\w*)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[-_\\s]([a-z\\d])(\\w*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13982usize,
        id: "ddcdbcd9db2a9cb7",
        pattern: "~{2}([^~]+)~{2}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/markdown-ansi/src/markdown-ansi.js",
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
        index: 13029usize,
        id: "e6030c9907aa88b4",
        pattern: "_{2}([^_]+)_{2}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/markdown-ansi/src/markdown-ansi.js",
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
        index: 3476usize,
        id: "1b01d868918c1e2b",
        pattern: ".*[/\\\\]([^/\\\\]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/web/src/components/sourceChooser.tsx",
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
        index: 3475usize,
        id: "8dc414af213c154d",
        pattern: ".*[/\\\\](.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/trace/traceActions.ts",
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
        index: 8241usize,
        id: "46378b45bf887d8e",
        pattern: "\\s*[,|]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 8238usize,
        id: "af1ef3fdc745d553",
        pattern: "\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/extractSourceMap.js",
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
        index: 8261usize,
        id: "2bd8566bcfb4dc49",
        pattern: "\\s*\\*+\\/\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 8272usize,
        id: "2886049680fe536d",
        pattern: "\\s*\\t*,\\s*\\t*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/browser_patches/firefox/juggler/NetworkObserver.js",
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
        index: 8160usize,
        id: "028ff9cd25adf3ae",
        pattern: "\\s*!default",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/css-declaration.js",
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
        index: 8161usize,
        id: "63fc13076bfd9a9e",
        pattern: "\\s*!global",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/css-declaration.js",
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
        index: 8233usize,
        id: "65ded63d60c9f378",
        pattern: "\\s*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 8291usize,
        id: "65df193d60ca6551",
        pattern: "\\s*}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/tag.js",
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
        index: 5921usize,
        id: "ac525604ea5e2b6d",
        pattern: "[^:]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-github/sources/githubUtils.ts",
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
        index: 8258usize,
        id: "e40ce44b778a98fc",
        pattern: "\\s*\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 8221usize,
        id: "70905d66a27b9b71",
        pattern: "\\s*--experimental-loader\\s+\\S*\\.pnp\\.loader\\.mjs\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-pnp/sources/index.ts",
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
        index: 8223usize,
        id: "933220bb8173a9c0",
        pattern: "\\s*--require\\s+\\S*\\.pnp\\.c?js\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-exec/sources/ExecFetcher.ts",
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
        index: 8264usize,
        id: "09c8d7733f4b10eb",
        pattern: "\\s*\\/\\*+\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 5740usize,
        id: "676df540e3283fdd",
        pattern: "[\\s\\n]*\\/\\*![\\s\\S]*?\\*\\/[\\s\\n]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/integrations/utils.ts",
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
        index: 8234usize,
        id: "1692f70efc3221a5",
        pattern: "\\s*>\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 8273usize,
        id: "5960e0f972586897",
        pattern: "\\s*\\|\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tools/scripts/tsc/generate-ts-ast.ts",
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
        index: 8218usize,
        id: "79807ba7f498434f",
        pattern: "\\s*,\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/eslint/eslint-helpers.js",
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
        index: 8274usize,
        id: "dbdf3cabdbe82687",
        pattern: "\\s*\\|\\|\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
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
        index: 5989usize,
        id: "f60735296d5c1e0c",
        pattern: "[^\\n]*node:internal\\/[^\\n]*\\n?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 5855usize,
        id: "3761aa65b9f5a056",
        pattern: "[^ ]* [^ ]* (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/cdp/HTTPResponse.ts",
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
        index: 8159usize,
        id: "52cd56358bbe412c",
        pattern: "\\s*!\\s*important",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/css-declaration.js",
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
        index: 8266usize,
        id: "e11fa4e4a81107ce",
        pattern: "\\s*\\/\\s*<alpha-value>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-js-config.ts",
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
        index: 8259usize,
        id: "c092292b3c75b651",
        pattern: "\\s*\\* ?",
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
        index: 5350usize,
        id: "a2ae616bdba11903",
        pattern: "[$@]?[_a-z\\u0080-\\uFFFF][\\w\\u0080-\\uFFFF-]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/misc.js",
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
        index: 6216usize,
        id: "b165bd2f58da40be",
        pattern: "[iu]?vec\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 3358usize,
        id: "8cddeacb46f12925",
        pattern: "-?[^\\p{Uppercase_Letter}\\p{Lowercase_Letter}\\d]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/cli.js",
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
        index: 3359usize,
        id: "af184a8e22cffc2d",
        pattern: "-?\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 5443usize,
        id: "0a56b5b0d5d5e329",
        pattern: "[-_\\s]([a-z\\d])(\\w*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/utils.js",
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
    fn setup_rust_ddcdbcd9db2a9cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DDCDBCD9DB2A9CB7, GROUP_NAME, "count_rust_2_2_ddcdbcd9db2a9cb7")]
    #[bench::empty(args = (0usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddcdbcd9db2a9cb7)]
    fn rust_ddcdbcd9db2a9cb7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddcdbcd9db2a9cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddcdbcd9db2a9cb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDCDBCD9DB2A9CB7,
        GROUP_NAME,
        "count_rust_2_2_ddcdbcd9db2a9cb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddcdbcd9db2a9cb7)]
    fn reference_ddcdbcd9db2a9cb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddcdbcd9db2a9cb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6030c9907aa88b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E6030C9907AA88B4, GROUP_NAME, "count_rust_2_2_e6030c9907aa88b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6030c9907aa88b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6030c9907aa88b4)]
    fn rust_e6030c9907aa88b4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6030c9907aa88b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6030c9907aa88b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6030C9907AA88B4,
        GROUP_NAME,
        "count_rust_2_2_e6030c9907aa88b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6030c9907aa88b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6030c9907aa88b4)]
    fn reference_e6030c9907aa88b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6030c9907aa88b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b01d868918c1e2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B01D868918C1E2B,
        GROUP_NAME,
        "count_javascript_pattern_1b01d868918c1e2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b01d868918c1e2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b01d868918c1e2b)]
    fn native_1b01d868918c1e2b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b01d868918c1e2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b01d868918c1e2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B01D868918C1E2B,
        GROUP_NAME,
        "count_rust_pattern_1b01d868918c1e2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b01d868918c1e2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b01d868918c1e2b)]
    fn rust_1b01d868918c1e2b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b01d868918c1e2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b01d868918c1e2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B01D868918C1E2B,
        GROUP_NAME,
        "count_rust_pattern_1b01d868918c1e2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b01d868918c1e2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b01d868918c1e2b)]
    fn reference_1b01d868918c1e2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b01d868918c1e2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8dc414af213c154d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DC414AF213C154D,
        GROUP_NAME,
        "count_javascript_pattern_8dc414af213c154d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8dc414af213c154d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8dc414af213c154d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8dc414af213c154d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8dc414af213c154d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8dc414af213c154d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8dc414af213c154d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8dc414af213c154d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8dc414af213c154d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8dc414af213c154d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8dc414af213c154d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8dc414af213c154d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8dc414af213c154d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8dc414af213c154d)]
    fn native_8dc414af213c154d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8dc414af213c154d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dc414af213c154d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DC414AF213C154D,
        GROUP_NAME,
        "count_rust_pattern_8dc414af213c154d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dc414af213c154d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dc414af213c154d)]
    fn rust_8dc414af213c154d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dc414af213c154d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dc414af213c154d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DC414AF213C154D,
        GROUP_NAME,
        "count_rust_pattern_8dc414af213c154d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dc414af213c154d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dc414af213c154d)]
    fn reference_8dc414af213c154d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dc414af213c154d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46378b45bf887d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46378B45BF887D8E,
        GROUP_NAME,
        "count_javascript_s_46378b45bf887d8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46378b45bf887d8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46378b45bf887d8e)]
    fn native_46378b45bf887d8e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46378b45bf887d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46378b45bf887d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_46378B45BF887D8E, GROUP_NAME, "count_rust_s_46378b45bf887d8e")]
    #[bench::empty(args = (0usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46378b45bf887d8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46378b45bf887d8e)]
    fn rust_46378b45bf887d8e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46378b45bf887d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46378b45bf887d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46378B45BF887D8E,
        GROUP_NAME,
        "count_rust_s_46378b45bf887d8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46378b45bf887d8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46378b45bf887d8e)]
    fn reference_46378b45bf887d8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46378b45bf887d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af1ef3fdc745d553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF1EF3FDC745D553,
        GROUP_NAME,
        "count_javascript_s_s_sourcemappingurl_s_af1ef3fdc745d553"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::space_run(args = (8usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::alternating(args = (10usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af1ef3fdc745d553)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af1ef3fdc745d553)]
    fn native_af1ef3fdc745d553(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af1ef3fdc745d553"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af1ef3fdc745d553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF1EF3FDC745D553,
        GROUP_NAME,
        "count_rust_s_s_sourcemappingurl_s_af1ef3fdc745d553"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af1ef3fdc745d553)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af1ef3fdc745d553)]
    fn rust_af1ef3fdc745d553(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af1ef3fdc745d553"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af1ef3fdc745d553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF1EF3FDC745D553,
        GROUP_NAME,
        "count_rust_s_s_sourcemappingurl_s_af1ef3fdc745d553"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af1ef3fdc745d553)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af1ef3fdc745d553)]
    fn reference_af1ef3fdc745d553(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af1ef3fdc745d553"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bd8566bcfb4dc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BD8566BCFB4DC49,
        GROUP_NAME,
        "count_javascript_s_s_2bd8566bcfb4dc49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bd8566bcfb4dc49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bd8566bcfb4dc49)]
    fn native_2bd8566bcfb4dc49(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bd8566bcfb4dc49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bd8566bcfb4dc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2BD8566BCFB4DC49, GROUP_NAME, "count_rust_s_s_2bd8566bcfb4dc49")]
    #[bench::empty(args = (0usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bd8566bcfb4dc49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bd8566bcfb4dc49)]
    fn rust_2bd8566bcfb4dc49(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bd8566bcfb4dc49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bd8566bcfb4dc49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BD8566BCFB4DC49,
        GROUP_NAME,
        "count_rust_s_s_2bd8566bcfb4dc49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bd8566bcfb4dc49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bd8566bcfb4dc49)]
    fn reference_2bd8566bcfb4dc49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bd8566bcfb4dc49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2886049680fe536d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2886049680FE536D,
        GROUP_NAME,
        "count_javascript_s_t_s_t_2886049680fe536d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2886049680fe536d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2886049680fe536d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2886049680fe536d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2886049680fe536d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2886049680fe536d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2886049680fe536d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2886049680fe536d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2886049680fe536d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2886049680fe536d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2886049680fe536d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2886049680fe536d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2886049680fe536d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2886049680fe536d)]
    fn native_2886049680fe536d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2886049680fe536d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2886049680fe536d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2886049680FE536D,
        GROUP_NAME,
        "count_rust_s_t_s_t_2886049680fe536d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2886049680fe536d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2886049680fe536d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2886049680fe536d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2886049680fe536d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2886049680fe536d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2886049680fe536d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2886049680fe536d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2886049680fe536d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2886049680fe536d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2886049680fe536d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2886049680fe536d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2886049680fe536d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2886049680fe536d)]
    fn rust_2886049680fe536d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2886049680fe536d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2886049680fe536d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2886049680FE536D,
        GROUP_NAME,
        "count_rust_s_t_s_t_2886049680fe536d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2886049680fe536d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2886049680fe536d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2886049680fe536d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2886049680fe536d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2886049680fe536d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2886049680fe536d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2886049680fe536d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2886049680fe536d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2886049680fe536d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2886049680fe536d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2886049680fe536d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2886049680fe536d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2886049680fe536d)]
    fn reference_2886049680fe536d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2886049680fe536d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_028ff9cd25adf3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_028FF9CD25ADF3AE,
        GROUP_NAME,
        "count_javascript_s_default_028ff9cd25adf3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_028ff9cd25adf3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_028ff9cd25adf3ae)]
    fn native_028ff9cd25adf3ae(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_028ff9cd25adf3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_028ff9cd25adf3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_028FF9CD25ADF3AE,
        GROUP_NAME,
        "count_rust_s_default_028ff9cd25adf3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_028ff9cd25adf3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_028ff9cd25adf3ae)]
    fn rust_028ff9cd25adf3ae(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_028ff9cd25adf3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_028ff9cd25adf3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_028FF9CD25ADF3AE,
        GROUP_NAME,
        "count_rust_s_default_028ff9cd25adf3ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_028ff9cd25adf3ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_028ff9cd25adf3ae)]
    fn reference_028ff9cd25adf3ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_028ff9cd25adf3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63fc13076bfd9a9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63FC13076BFD9A9E,
        GROUP_NAME,
        "count_javascript_s_global_63fc13076bfd9a9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63fc13076bfd9a9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63fc13076bfd9a9e)]
    fn native_63fc13076bfd9a9e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63fc13076bfd9a9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63fc13076bfd9a9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63FC13076BFD9A9E,
        GROUP_NAME,
        "count_rust_s_global_63fc13076bfd9a9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63fc13076bfd9a9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63fc13076bfd9a9e)]
    fn rust_63fc13076bfd9a9e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63fc13076bfd9a9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63fc13076bfd9a9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63FC13076BFD9A9E,
        GROUP_NAME,
        "count_rust_s_global_63fc13076bfd9a9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63fc13076bfd9a9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63fc13076bfd9a9e)]
    fn reference_63fc13076bfd9a9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63fc13076bfd9a9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65ded63d60c9f378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65DED63D60C9F378,
        GROUP_NAME,
        "count_javascript_s_65ded63d60c9f378"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::space_run(args = (8usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::alternating(args = (10usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65ded63d60c9f378)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65ded63d60c9f378)]
    fn native_65ded63d60c9f378(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65ded63d60c9f378"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65ded63d60c9f378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65DED63D60C9F378, GROUP_NAME, "count_rust_s_65ded63d60c9f378")]
    #[bench::empty(args = (0usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65ded63d60c9f378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65ded63d60c9f378)]
    fn rust_65ded63d60c9f378(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65ded63d60c9f378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65ded63d60c9f378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DED63D60C9F378,
        GROUP_NAME,
        "count_rust_s_65ded63d60c9f378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65ded63d60c9f378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65ded63d60c9f378)]
    fn reference_65ded63d60c9f378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65ded63d60c9f378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65df193d60ca6551(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65DF193D60CA6551,
        GROUP_NAME,
        "count_javascript_s_65df193d60ca6551"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65df193d60ca6551)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65df193d60ca6551)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65df193d60ca6551)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65df193d60ca6551)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65df193d60ca6551)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65df193d60ca6551)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65df193d60ca6551)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65df193d60ca6551)]
    #[bench::space_run(args = (8usize), setup = setup_native_65df193d60ca6551)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65df193d60ca6551)]
    #[bench::alternating(args = (10usize), setup = setup_native_65df193d60ca6551)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65df193d60ca6551)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65df193d60ca6551)]
    fn native_65df193d60ca6551(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65df193d60ca6551"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65df193d60ca6551(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65DF193D60CA6551, GROUP_NAME, "count_rust_s_65df193d60ca6551")]
    #[bench::empty(args = (0usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65df193d60ca6551)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65df193d60ca6551)]
    fn rust_65df193d60ca6551(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65df193d60ca6551"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65df193d60ca6551(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DF193D60CA6551,
        GROUP_NAME,
        "count_rust_s_65df193d60ca6551"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65df193d60ca6551)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65df193d60ca6551)]
    fn reference_65df193d60ca6551(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65df193d60ca6551"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac525604ea5e2b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC525604EA5E2B6D,
        GROUP_NAME,
        "count_rust_pattern_ac525604ea5e2b6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac525604ea5e2b6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac525604ea5e2b6d)]
    fn rust_ac525604ea5e2b6d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac525604ea5e2b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac525604ea5e2b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC525604EA5E2B6D,
        GROUP_NAME,
        "count_rust_pattern_ac525604ea5e2b6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac525604ea5e2b6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac525604ea5e2b6d)]
    fn reference_ac525604ea5e2b6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac525604ea5e2b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e40ce44b778a98fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E40CE44B778A98FC,
        GROUP_NAME,
        "count_javascript_s_e40ce44b778a98fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e40ce44b778a98fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e40ce44b778a98fc)]
    fn native_e40ce44b778a98fc(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e40ce44b778a98fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e40ce44b778a98fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E40CE44B778A98FC, GROUP_NAME, "count_rust_s_e40ce44b778a98fc")]
    #[bench::empty(args = (0usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e40ce44b778a98fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e40ce44b778a98fc)]
    fn rust_e40ce44b778a98fc(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e40ce44b778a98fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e40ce44b778a98fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E40CE44B778A98FC,
        GROUP_NAME,
        "count_rust_s_e40ce44b778a98fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e40ce44b778a98fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e40ce44b778a98fc)]
    fn reference_e40ce44b778a98fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e40ce44b778a98fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70905d66a27b9b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70905D66A27B9B71,
        GROUP_NAME,
        "count_javascript_s_experimental_loader_s_70905d66a27b9b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::space_run(args = (8usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::alternating(args = (10usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70905d66a27b9b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70905d66a27b9b71)]
    fn native_70905d66a27b9b71(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70905d66a27b9b71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70905d66a27b9b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70905D66A27B9B71,
        GROUP_NAME,
        "count_rust_s_experimental_loader_s_70905d66a27b9b71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70905d66a27b9b71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70905d66a27b9b71)]
    fn rust_70905d66a27b9b71(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70905d66a27b9b71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70905d66a27b9b71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70905D66A27B9B71,
        GROUP_NAME,
        "count_rust_s_experimental_loader_s_70905d66a27b9b71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70905d66a27b9b71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70905d66a27b9b71)]
    fn reference_70905d66a27b9b71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70905d66a27b9b71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_933220bb8173a9c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_933220BB8173A9C0,
        GROUP_NAME,
        "count_javascript_s_require_s_s_933220bb8173a9c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_933220bb8173a9c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_933220bb8173a9c0)]
    fn native_933220bb8173a9c0(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_933220bb8173a9c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_933220bb8173a9c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_933220BB8173A9C0,
        GROUP_NAME,
        "count_rust_s_require_s_s_933220bb8173a9c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_933220bb8173a9c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_933220bb8173a9c0)]
    fn rust_933220bb8173a9c0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_933220bb8173a9c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_933220bb8173a9c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_933220BB8173A9C0,
        GROUP_NAME,
        "count_rust_s_require_s_s_933220bb8173a9c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_933220bb8173a9c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_933220bb8173a9c0)]
    fn reference_933220bb8173a9c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_933220bb8173a9c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09c8d7733f4b10eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09C8D7733F4B10EB,
        GROUP_NAME,
        "count_javascript_s_s_09c8d7733f4b10eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09c8d7733f4b10eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09c8d7733f4b10eb)]
    fn native_09c8d7733f4b10eb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09c8d7733f4b10eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09c8d7733f4b10eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09C8D7733F4B10EB, GROUP_NAME, "count_rust_s_s_09c8d7733f4b10eb")]
    #[bench::empty(args = (0usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09c8d7733f4b10eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09c8d7733f4b10eb)]
    fn rust_09c8d7733f4b10eb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09c8d7733f4b10eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09c8d7733f4b10eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09C8D7733F4B10EB,
        GROUP_NAME,
        "count_rust_s_s_09c8d7733f4b10eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09c8d7733f4b10eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09c8d7733f4b10eb)]
    fn reference_09c8d7733f4b10eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09c8d7733f4b10eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_676df540e3283fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_676DF540E3283FDD,
        GROUP_NAME,
        "count_javascript_s_n_s_s_676df540e3283fdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_676df540e3283fdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_676df540e3283fdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_676df540e3283fdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_676df540e3283fdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_676df540e3283fdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_676df540e3283fdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_676df540e3283fdd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_676df540e3283fdd)]
    #[bench::space_run(args = (8usize), setup = setup_native_676df540e3283fdd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_676df540e3283fdd)]
    #[bench::alternating(args = (10usize), setup = setup_native_676df540e3283fdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_676df540e3283fdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_676df540e3283fdd)]
    fn native_676df540e3283fdd(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_676df540e3283fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_676df540e3283fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_676DF540E3283FDD,
        GROUP_NAME,
        "count_rust_s_n_s_s_676df540e3283fdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_676df540e3283fdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_676df540e3283fdd)]
    fn rust_676df540e3283fdd(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_676df540e3283fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_676df540e3283fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_676DF540E3283FDD,
        GROUP_NAME,
        "count_rust_s_n_s_s_676df540e3283fdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_676df540e3283fdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_676df540e3283fdd)]
    fn reference_676df540e3283fdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_676df540e3283fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1692f70efc3221a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1692F70EFC3221A5,
        GROUP_NAME,
        "count_javascript_s_s_1692f70efc3221a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1692f70efc3221a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1692f70efc3221a5)]
    fn native_1692f70efc3221a5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1692f70efc3221a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1692f70efc3221a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1692F70EFC3221A5, GROUP_NAME, "count_rust_s_s_1692f70efc3221a5")]
    #[bench::empty(args = (0usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1692f70efc3221a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1692f70efc3221a5)]
    fn rust_1692f70efc3221a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1692f70efc3221a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1692f70efc3221a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1692F70EFC3221A5,
        GROUP_NAME,
        "count_rust_s_s_1692f70efc3221a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1692f70efc3221a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1692f70efc3221a5)]
    fn reference_1692f70efc3221a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1692f70efc3221a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5960e0f972586897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5960E0F972586897,
        GROUP_NAME,
        "count_javascript_s_s_5960e0f972586897"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5960e0f972586897)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5960e0f972586897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5960e0f972586897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5960e0f972586897)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5960e0f972586897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5960e0f972586897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5960e0f972586897)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5960e0f972586897)]
    #[bench::space_run(args = (8usize), setup = setup_native_5960e0f972586897)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5960e0f972586897)]
    #[bench::alternating(args = (10usize), setup = setup_native_5960e0f972586897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5960e0f972586897)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5960e0f972586897)]
    fn native_5960e0f972586897(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5960e0f972586897"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5960e0f972586897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5960E0F972586897, GROUP_NAME, "count_rust_s_s_5960e0f972586897")]
    #[bench::empty(args = (0usize), setup = setup_rust_5960e0f972586897)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5960e0f972586897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5960e0f972586897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5960e0f972586897)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5960e0f972586897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5960e0f972586897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5960e0f972586897)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5960e0f972586897)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5960e0f972586897)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5960e0f972586897)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5960e0f972586897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5960e0f972586897)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5960e0f972586897)]
    fn rust_5960e0f972586897(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5960e0f972586897"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5960e0f972586897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5960E0F972586897,
        GROUP_NAME,
        "count_rust_s_s_5960e0f972586897"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5960e0f972586897)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5960e0f972586897)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5960e0f972586897)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5960e0f972586897)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5960e0f972586897)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5960e0f972586897)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5960e0f972586897)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5960e0f972586897)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5960e0f972586897)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5960e0f972586897)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5960e0f972586897)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5960e0f972586897)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5960e0f972586897)]
    fn reference_5960e0f972586897(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5960e0f972586897"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79807ba7f498434f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79807BA7F498434F,
        GROUP_NAME,
        "count_javascript_s_s_79807ba7f498434f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79807ba7f498434f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79807ba7f498434f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79807ba7f498434f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79807ba7f498434f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79807ba7f498434f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79807ba7f498434f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79807ba7f498434f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79807ba7f498434f)]
    #[bench::space_run(args = (8usize), setup = setup_native_79807ba7f498434f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79807ba7f498434f)]
    #[bench::alternating(args = (10usize), setup = setup_native_79807ba7f498434f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79807ba7f498434f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79807ba7f498434f)]
    fn native_79807ba7f498434f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79807ba7f498434f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79807ba7f498434f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79807BA7F498434F, GROUP_NAME, "count_rust_s_s_79807ba7f498434f")]
    #[bench::empty(args = (0usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79807ba7f498434f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79807ba7f498434f)]
    fn rust_79807ba7f498434f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79807ba7f498434f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79807ba7f498434f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79807BA7F498434F,
        GROUP_NAME,
        "count_rust_s_s_79807ba7f498434f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79807ba7f498434f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79807ba7f498434f)]
    fn reference_79807ba7f498434f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79807ba7f498434f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbdf3cabdbe82687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBDF3CABDBE82687,
        GROUP_NAME,
        "count_javascript_s_s_dbdf3cabdbe82687"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbdf3cabdbe82687)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbdf3cabdbe82687)]
    fn native_dbdf3cabdbe82687(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbdf3cabdbe82687"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbdf3cabdbe82687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DBDF3CABDBE82687, GROUP_NAME, "count_rust_s_s_dbdf3cabdbe82687")]
    #[bench::empty(args = (0usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbdf3cabdbe82687)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbdf3cabdbe82687)]
    fn rust_dbdf3cabdbe82687(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbdf3cabdbe82687"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbdf3cabdbe82687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBDF3CABDBE82687,
        GROUP_NAME,
        "count_rust_s_s_dbdf3cabdbe82687"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbdf3cabdbe82687)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbdf3cabdbe82687)]
    fn reference_dbdf3cabdbe82687(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbdf3cabdbe82687"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f60735296d5c1e0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F60735296D5C1E0C,
        GROUP_NAME,
        "count_rust_n_node_internal_n_f60735296d5c1e0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f60735296d5c1e0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f60735296d5c1e0c)]
    fn rust_f60735296d5c1e0c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f60735296d5c1e0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f60735296d5c1e0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F60735296D5C1E0C,
        GROUP_NAME,
        "count_rust_n_node_internal_n_f60735296d5c1e0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f60735296d5c1e0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f60735296d5c1e0c)]
    fn reference_f60735296d5c1e0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f60735296d5c1e0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3761aa65b9f5a056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3761AA65B9F5A056,
        GROUP_NAME,
        "count_javascript_pattern_3761aa65b9f5a056"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::space_run(args = (8usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::alternating(args = (10usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3761aa65b9f5a056)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3761aa65b9f5a056)]
    fn native_3761aa65b9f5a056(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3761aa65b9f5a056"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3761aa65b9f5a056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3761AA65B9F5A056,
        GROUP_NAME,
        "count_rust_pattern_3761aa65b9f5a056"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3761aa65b9f5a056)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3761aa65b9f5a056)]
    fn rust_3761aa65b9f5a056(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3761aa65b9f5a056"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3761aa65b9f5a056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3761AA65B9F5A056,
        GROUP_NAME,
        "count_rust_pattern_3761aa65b9f5a056"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3761aa65b9f5a056)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3761aa65b9f5a056)]
    fn reference_3761aa65b9f5a056(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3761aa65b9f5a056"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52cd56358bbe412c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52CD56358BBE412C,
        GROUP_NAME,
        "count_javascript_s_s_important_52cd56358bbe412c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::space_run(args = (8usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::alternating(args = (10usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52cd56358bbe412c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52cd56358bbe412c)]
    fn native_52cd56358bbe412c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52cd56358bbe412c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52cd56358bbe412c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52CD56358BBE412C,
        GROUP_NAME,
        "count_rust_s_s_important_52cd56358bbe412c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52cd56358bbe412c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52cd56358bbe412c)]
    fn rust_52cd56358bbe412c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52cd56358bbe412c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52cd56358bbe412c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CD56358BBE412C,
        GROUP_NAME,
        "count_rust_s_s_important_52cd56358bbe412c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52cd56358bbe412c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52cd56358bbe412c)]
    fn reference_52cd56358bbe412c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52cd56358bbe412c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e11fa4e4a81107ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E11FA4E4A81107CE,
        GROUP_NAME,
        "count_javascript_s_s_alpha_value_e11fa4e4a81107ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e11fa4e4a81107ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e11fa4e4a81107ce)]
    fn native_e11fa4e4a81107ce(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e11fa4e4a81107ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e11fa4e4a81107ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E11FA4E4A81107CE,
        GROUP_NAME,
        "count_rust_s_s_alpha_value_e11fa4e4a81107ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e11fa4e4a81107ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e11fa4e4a81107ce)]
    fn rust_e11fa4e4a81107ce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e11fa4e4a81107ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e11fa4e4a81107ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E11FA4E4A81107CE,
        GROUP_NAME,
        "count_rust_s_s_alpha_value_e11fa4e4a81107ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e11fa4e4a81107ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e11fa4e4a81107ce)]
    fn reference_e11fa4e4a81107ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e11fa4e4a81107ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c092292b3c75b651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C092292B3C75B651,
        GROUP_NAME,
        "count_javascript_s_c092292b3c75b651"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c092292b3c75b651)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c092292b3c75b651)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c092292b3c75b651)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c092292b3c75b651)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c092292b3c75b651)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c092292b3c75b651)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c092292b3c75b651)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c092292b3c75b651)]
    #[bench::space_run(args = (8usize), setup = setup_native_c092292b3c75b651)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c092292b3c75b651)]
    #[bench::alternating(args = (10usize), setup = setup_native_c092292b3c75b651)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c092292b3c75b651)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c092292b3c75b651)]
    fn native_c092292b3c75b651(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c092292b3c75b651"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c092292b3c75b651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C092292B3C75B651, GROUP_NAME, "count_rust_s_c092292b3c75b651")]
    #[bench::empty(args = (0usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c092292b3c75b651)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c092292b3c75b651)]
    fn rust_c092292b3c75b651(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c092292b3c75b651"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c092292b3c75b651(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C092292B3C75B651,
        GROUP_NAME,
        "count_rust_s_c092292b3c75b651"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c092292b3c75b651)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c092292b3c75b651)]
    fn reference_c092292b3c75b651(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c092292b3c75b651"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2ae616bdba11903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2AE616BDBA11903,
        GROUP_NAME,
        "count_javascript_a_z_u0080_uffff_a2ae616bdba11903"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2ae616bdba11903)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2ae616bdba11903)]
    fn native_a2ae616bdba11903(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2ae616bdba11903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2ae616bdba11903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2AE616BDBA11903,
        GROUP_NAME,
        "count_rust_a_z_u0080_uffff_a2ae616bdba11903"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2ae616bdba11903)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2ae616bdba11903)]
    fn rust_a2ae616bdba11903(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2ae616bdba11903"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2ae616bdba11903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2AE616BDBA11903,
        GROUP_NAME,
        "count_rust_a_z_u0080_uffff_a2ae616bdba11903"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2ae616bdba11903)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2ae616bdba11903)]
    fn reference_a2ae616bdba11903(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2ae616bdba11903"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b165bd2f58da40be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B165BD2F58DA40BE,
        GROUP_NAME,
        "count_javascript_iu_vec_d_b165bd2f58da40be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::space_run(args = (8usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::alternating(args = (10usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b165bd2f58da40be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b165bd2f58da40be)]
    fn native_b165bd2f58da40be(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b165bd2f58da40be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b165bd2f58da40be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B165BD2F58DA40BE,
        GROUP_NAME,
        "count_rust_iu_vec_d_b165bd2f58da40be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b165bd2f58da40be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b165bd2f58da40be)]
    fn rust_b165bd2f58da40be(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b165bd2f58da40be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b165bd2f58da40be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B165BD2F58DA40BE,
        GROUP_NAME,
        "count_rust_iu_vec_d_b165bd2f58da40be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b165bd2f58da40be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b165bd2f58da40be)]
    fn reference_b165bd2f58da40be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b165bd2f58da40be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cddeacb46f12925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CDDEACB46F12925,
        GROUP_NAME,
        "count_javascript_p_uppercase_letter_p_8cddeacb46f12925"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cddeacb46f12925)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cddeacb46f12925)]
    fn native_8cddeacb46f12925(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cddeacb46f12925"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cddeacb46f12925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CDDEACB46F12925,
        GROUP_NAME,
        "count_rust_p_uppercase_letter_p_8cddeacb46f12925"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cddeacb46f12925)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cddeacb46f12925)]
    fn rust_8cddeacb46f12925(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cddeacb46f12925"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cddeacb46f12925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CDDEACB46F12925,
        GROUP_NAME,
        "count_rust_p_uppercase_letter_p_8cddeacb46f12925"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cddeacb46f12925)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cddeacb46f12925)]
    fn reference_8cddeacb46f12925(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cddeacb46f12925"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af184a8e22cffc2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF184A8E22CFFC2D,
        GROUP_NAME,
        "count_javascript_d_af184a8e22cffc2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af184a8e22cffc2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af184a8e22cffc2d)]
    fn native_af184a8e22cffc2d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af184a8e22cffc2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af184a8e22cffc2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AF184A8E22CFFC2D, GROUP_NAME, "count_rust_d_af184a8e22cffc2d")]
    #[bench::empty(args = (0usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af184a8e22cffc2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af184a8e22cffc2d)]
    fn rust_af184a8e22cffc2d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af184a8e22cffc2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af184a8e22cffc2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF184A8E22CFFC2D,
        GROUP_NAME,
        "count_rust_d_af184a8e22cffc2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af184a8e22cffc2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af184a8e22cffc2d)]
    fn reference_af184a8e22cffc2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af184a8e22cffc2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a56b5b0d5d5e329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A56B5B0D5D5E329,
        GROUP_NAME,
        "count_javascript_s_a_z_d_0a56b5b0d5d5e329"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a56b5b0d5d5e329)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a56b5b0d5d5e329)]
    fn native_0a56b5b0d5d5e329(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a56b5b0d5d5e329"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a56b5b0d5d5e329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A56B5B0D5D5E329,
        GROUP_NAME,
        "count_rust_s_a_z_d_0a56b5b0d5d5e329"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a56b5b0d5d5e329)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a56b5b0d5d5e329)]
    fn rust_0a56b5b0d5d5e329(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a56b5b0d5d5e329"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a56b5b0d5d5e329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A56B5B0D5D5E329,
        GROUP_NAME,
        "count_rust_s_a_z_d_0a56b5b0d5d5e329"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a56b5b0d5d5e329)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a56b5b0d5d5e329)]
    fn reference_0a56b5b0d5d5e329(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a56b5b0d5d5e329"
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
                criterion::BenchmarkId::new(RUST_DDCDBCD9DB2A9CB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddcdbcd9db2a9cb7(regime);
                    bencher.iter(|| rust_ddcdbcd9db2a9cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDCDBCD9DB2A9CB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddcdbcd9db2a9cb7(regime);
                    bencher.iter(|| reference_ddcdbcd9db2a9cb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6030C9907AA88B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6030c9907aa88b4(regime);
                    bencher.iter(|| rust_e6030c9907aa88b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6030C9907AA88B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6030c9907aa88b4(regime);
                    bencher.iter(|| reference_e6030c9907aa88b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B01D868918C1E2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b01d868918c1e2b(regime);
                    bencher.iter(|| native_1b01d868918c1e2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B01D868918C1E2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b01d868918c1e2b(regime);
                    bencher.iter(|| rust_1b01d868918c1e2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B01D868918C1E2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b01d868918c1e2b(regime);
                    bencher.iter(|| reference_1b01d868918c1e2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DC414AF213C154D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8dc414af213c154d(regime);
                    bencher.iter(|| native_8dc414af213c154d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DC414AF213C154D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dc414af213c154d(regime);
                    bencher.iter(|| rust_8dc414af213c154d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DC414AF213C154D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dc414af213c154d(regime);
                    bencher.iter(|| reference_8dc414af213c154d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46378B45BF887D8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46378b45bf887d8e(regime);
                    bencher.iter(|| native_46378b45bf887d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46378B45BF887D8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46378b45bf887d8e(regime);
                    bencher.iter(|| rust_46378b45bf887d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46378B45BF887D8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46378b45bf887d8e(regime);
                    bencher.iter(|| reference_46378b45bf887d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF1EF3FDC745D553.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af1ef3fdc745d553(regime);
                    bencher.iter(|| native_af1ef3fdc745d553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF1EF3FDC745D553.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af1ef3fdc745d553(regime);
                    bencher.iter(|| rust_af1ef3fdc745d553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF1EF3FDC745D553.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af1ef3fdc745d553(regime);
                    bencher.iter(|| reference_af1ef3fdc745d553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BD8566BCFB4DC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bd8566bcfb4dc49(regime);
                    bencher.iter(|| native_2bd8566bcfb4dc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BD8566BCFB4DC49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bd8566bcfb4dc49(regime);
                    bencher.iter(|| rust_2bd8566bcfb4dc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BD8566BCFB4DC49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bd8566bcfb4dc49(regime);
                    bencher.iter(|| reference_2bd8566bcfb4dc49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2886049680FE536D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2886049680fe536d(regime);
                    bencher.iter(|| native_2886049680fe536d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2886049680FE536D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2886049680fe536d(regime);
                    bencher.iter(|| rust_2886049680fe536d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2886049680FE536D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2886049680fe536d(regime);
                    bencher.iter(|| reference_2886049680fe536d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_028FF9CD25ADF3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_028ff9cd25adf3ae(regime);
                    bencher.iter(|| native_028ff9cd25adf3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_028FF9CD25ADF3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_028ff9cd25adf3ae(regime);
                    bencher.iter(|| rust_028ff9cd25adf3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_028FF9CD25ADF3AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_028ff9cd25adf3ae(regime);
                    bencher.iter(|| reference_028ff9cd25adf3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63FC13076BFD9A9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63fc13076bfd9a9e(regime);
                    bencher.iter(|| native_63fc13076bfd9a9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63FC13076BFD9A9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63fc13076bfd9a9e(regime);
                    bencher.iter(|| rust_63fc13076bfd9a9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63FC13076BFD9A9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63fc13076bfd9a9e(regime);
                    bencher.iter(|| reference_63fc13076bfd9a9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65DED63D60C9F378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65ded63d60c9f378(regime);
                    bencher.iter(|| native_65ded63d60c9f378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DED63D60C9F378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65ded63d60c9f378(regime);
                    bencher.iter(|| rust_65ded63d60c9f378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DED63D60C9F378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65ded63d60c9f378(regime);
                    bencher.iter(|| reference_65ded63d60c9f378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65DF193D60CA6551.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65df193d60ca6551(regime);
                    bencher.iter(|| native_65df193d60ca6551(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DF193D60CA6551.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65df193d60ca6551(regime);
                    bencher.iter(|| rust_65df193d60ca6551(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DF193D60CA6551.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65df193d60ca6551(regime);
                    bencher.iter(|| reference_65df193d60ca6551(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC525604EA5E2B6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac525604ea5e2b6d(regime);
                    bencher.iter(|| rust_ac525604ea5e2b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC525604EA5E2B6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac525604ea5e2b6d(regime);
                    bencher.iter(|| reference_ac525604ea5e2b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E40CE44B778A98FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e40ce44b778a98fc(regime);
                    bencher.iter(|| native_e40ce44b778a98fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E40CE44B778A98FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e40ce44b778a98fc(regime);
                    bencher.iter(|| rust_e40ce44b778a98fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E40CE44B778A98FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e40ce44b778a98fc(regime);
                    bencher.iter(|| reference_e40ce44b778a98fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70905D66A27B9B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70905d66a27b9b71(regime);
                    bencher.iter(|| native_70905d66a27b9b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70905D66A27B9B71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70905d66a27b9b71(regime);
                    bencher.iter(|| rust_70905d66a27b9b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70905D66A27B9B71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70905d66a27b9b71(regime);
                    bencher.iter(|| reference_70905d66a27b9b71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_933220BB8173A9C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_933220bb8173a9c0(regime);
                    bencher.iter(|| native_933220bb8173a9c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_933220BB8173A9C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_933220bb8173a9c0(regime);
                    bencher.iter(|| rust_933220bb8173a9c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_933220BB8173A9C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_933220bb8173a9c0(regime);
                    bencher.iter(|| reference_933220bb8173a9c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09C8D7733F4B10EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09c8d7733f4b10eb(regime);
                    bencher.iter(|| native_09c8d7733f4b10eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09C8D7733F4B10EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09c8d7733f4b10eb(regime);
                    bencher.iter(|| rust_09c8d7733f4b10eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09C8D7733F4B10EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09c8d7733f4b10eb(regime);
                    bencher.iter(|| reference_09c8d7733f4b10eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_676DF540E3283FDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_676df540e3283fdd(regime);
                    bencher.iter(|| native_676df540e3283fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_676DF540E3283FDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_676df540e3283fdd(regime);
                    bencher.iter(|| rust_676df540e3283fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_676DF540E3283FDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_676df540e3283fdd(regime);
                    bencher.iter(|| reference_676df540e3283fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1692F70EFC3221A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1692f70efc3221a5(regime);
                    bencher.iter(|| native_1692f70efc3221a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1692F70EFC3221A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1692f70efc3221a5(regime);
                    bencher.iter(|| rust_1692f70efc3221a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1692F70EFC3221A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1692f70efc3221a5(regime);
                    bencher.iter(|| reference_1692f70efc3221a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5960E0F972586897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5960e0f972586897(regime);
                    bencher.iter(|| native_5960e0f972586897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5960E0F972586897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5960e0f972586897(regime);
                    bencher.iter(|| rust_5960e0f972586897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5960E0F972586897.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5960e0f972586897(regime);
                    bencher.iter(|| reference_5960e0f972586897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79807BA7F498434F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79807ba7f498434f(regime);
                    bencher.iter(|| native_79807ba7f498434f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79807BA7F498434F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79807ba7f498434f(regime);
                    bencher.iter(|| rust_79807ba7f498434f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79807BA7F498434F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79807ba7f498434f(regime);
                    bencher.iter(|| reference_79807ba7f498434f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBDF3CABDBE82687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbdf3cabdbe82687(regime);
                    bencher.iter(|| native_dbdf3cabdbe82687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBDF3CABDBE82687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbdf3cabdbe82687(regime);
                    bencher.iter(|| rust_dbdf3cabdbe82687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBDF3CABDBE82687.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbdf3cabdbe82687(regime);
                    bencher.iter(|| reference_dbdf3cabdbe82687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F60735296D5C1E0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f60735296d5c1e0c(regime);
                    bencher.iter(|| rust_f60735296d5c1e0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F60735296D5C1E0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f60735296d5c1e0c(regime);
                    bencher.iter(|| reference_f60735296d5c1e0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3761AA65B9F5A056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3761aa65b9f5a056(regime);
                    bencher.iter(|| native_3761aa65b9f5a056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3761AA65B9F5A056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3761aa65b9f5a056(regime);
                    bencher.iter(|| rust_3761aa65b9f5a056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3761AA65B9F5A056.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3761aa65b9f5a056(regime);
                    bencher.iter(|| reference_3761aa65b9f5a056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52CD56358BBE412C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52cd56358bbe412c(regime);
                    bencher.iter(|| native_52cd56358bbe412c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52CD56358BBE412C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52cd56358bbe412c(regime);
                    bencher.iter(|| rust_52cd56358bbe412c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CD56358BBE412C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52cd56358bbe412c(regime);
                    bencher.iter(|| reference_52cd56358bbe412c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E11FA4E4A81107CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e11fa4e4a81107ce(regime);
                    bencher.iter(|| native_e11fa4e4a81107ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E11FA4E4A81107CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e11fa4e4a81107ce(regime);
                    bencher.iter(|| rust_e11fa4e4a81107ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E11FA4E4A81107CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e11fa4e4a81107ce(regime);
                    bencher.iter(|| reference_e11fa4e4a81107ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C092292B3C75B651.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c092292b3c75b651(regime);
                    bencher.iter(|| native_c092292b3c75b651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C092292B3C75B651.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c092292b3c75b651(regime);
                    bencher.iter(|| rust_c092292b3c75b651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C092292B3C75B651.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c092292b3c75b651(regime);
                    bencher.iter(|| reference_c092292b3c75b651(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2AE616BDBA11903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2ae616bdba11903(regime);
                    bencher.iter(|| native_a2ae616bdba11903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2AE616BDBA11903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2ae616bdba11903(regime);
                    bencher.iter(|| rust_a2ae616bdba11903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2AE616BDBA11903.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2ae616bdba11903(regime);
                    bencher.iter(|| reference_a2ae616bdba11903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B165BD2F58DA40BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b165bd2f58da40be(regime);
                    bencher.iter(|| native_b165bd2f58da40be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B165BD2F58DA40BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b165bd2f58da40be(regime);
                    bencher.iter(|| rust_b165bd2f58da40be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B165BD2F58DA40BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b165bd2f58da40be(regime);
                    bencher.iter(|| reference_b165bd2f58da40be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CDDEACB46F12925.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cddeacb46f12925(regime);
                    bencher.iter(|| native_8cddeacb46f12925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CDDEACB46F12925.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cddeacb46f12925(regime);
                    bencher.iter(|| rust_8cddeacb46f12925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CDDEACB46F12925.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cddeacb46f12925(regime);
                    bencher.iter(|| reference_8cddeacb46f12925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF184A8E22CFFC2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af184a8e22cffc2d(regime);
                    bencher.iter(|| native_af184a8e22cffc2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF184A8E22CFFC2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af184a8e22cffc2d(regime);
                    bencher.iter(|| rust_af184a8e22cffc2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF184A8E22CFFC2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af184a8e22cffc2d(regime);
                    bencher.iter(|| reference_af184a8e22cffc2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A56B5B0D5D5E329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a56b5b0d5d5e329(regime);
                    bencher.iter(|| native_0a56b5b0d5d5e329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A56B5B0D5D5E329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a56b5b0d5d5e329(regime);
                    bencher.iter(|| rust_0a56b5b0d5d5e329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A56B5B0D5D5E329.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a56b5b0d5d5e329(regime);
                    bencher.iter(|| reference_0a56b5b0d5d5e329(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_DDCDBCD9DB2A9CB7 , REFERENCE_DDCDBCD9DB2A9CB7 , RUST_E6030C9907AA88B4 , REFERENCE_E6030C9907AA88B4 , NATIVE_1B01D868918C1E2B , RUST_1B01D868918C1E2B , REFERENCE_1B01D868918C1E2B , NATIVE_8DC414AF213C154D , RUST_8DC414AF213C154D , REFERENCE_8DC414AF213C154D , NATIVE_46378B45BF887D8E , RUST_46378B45BF887D8E , REFERENCE_46378B45BF887D8E , NATIVE_AF1EF3FDC745D553 , RUST_AF1EF3FDC745D553 , REFERENCE_AF1EF3FDC745D553 , NATIVE_2BD8566BCFB4DC49 , RUST_2BD8566BCFB4DC49 , REFERENCE_2BD8566BCFB4DC49 , NATIVE_2886049680FE536D , RUST_2886049680FE536D , REFERENCE_2886049680FE536D , NATIVE_028FF9CD25ADF3AE , RUST_028FF9CD25ADF3AE , REFERENCE_028FF9CD25ADF3AE , NATIVE_63FC13076BFD9A9E , RUST_63FC13076BFD9A9E , REFERENCE_63FC13076BFD9A9E , NATIVE_65DED63D60C9F378 , RUST_65DED63D60C9F378 , REFERENCE_65DED63D60C9F378 , NATIVE_65DF193D60CA6551 , RUST_65DF193D60CA6551 , REFERENCE_65DF193D60CA6551 , RUST_AC525604EA5E2B6D , REFERENCE_AC525604EA5E2B6D , NATIVE_E40CE44B778A98FC , RUST_E40CE44B778A98FC , REFERENCE_E40CE44B778A98FC , NATIVE_70905D66A27B9B71 , RUST_70905D66A27B9B71 , REFERENCE_70905D66A27B9B71 , NATIVE_933220BB8173A9C0 , RUST_933220BB8173A9C0 , REFERENCE_933220BB8173A9C0 , NATIVE_09C8D7733F4B10EB , RUST_09C8D7733F4B10EB , REFERENCE_09C8D7733F4B10EB , NATIVE_676DF540E3283FDD , RUST_676DF540E3283FDD , REFERENCE_676DF540E3283FDD , NATIVE_1692F70EFC3221A5 , RUST_1692F70EFC3221A5 , REFERENCE_1692F70EFC3221A5 , NATIVE_5960E0F972586897 , RUST_5960E0F972586897 , REFERENCE_5960E0F972586897 , NATIVE_79807BA7F498434F , RUST_79807BA7F498434F , REFERENCE_79807BA7F498434F , NATIVE_DBDF3CABDBE82687 , RUST_DBDF3CABDBE82687 , REFERENCE_DBDF3CABDBE82687 , RUST_F60735296D5C1E0C , REFERENCE_F60735296D5C1E0C , NATIVE_3761AA65B9F5A056 , RUST_3761AA65B9F5A056 , REFERENCE_3761AA65B9F5A056 , NATIVE_52CD56358BBE412C , RUST_52CD56358BBE412C , REFERENCE_52CD56358BBE412C , NATIVE_E11FA4E4A81107CE , RUST_E11FA4E4A81107CE , REFERENCE_E11FA4E4A81107CE , NATIVE_C092292B3C75B651 , RUST_C092292B3C75B651 , REFERENCE_C092292B3C75B651 , NATIVE_A2AE616BDBA11903 , RUST_A2AE616BDBA11903 , REFERENCE_A2AE616BDBA11903 , NATIVE_B165BD2F58DA40BE , RUST_B165BD2F58DA40BE , REFERENCE_B165BD2F58DA40BE , NATIVE_8CDDEACB46F12925 , RUST_8CDDEACB46F12925 , REFERENCE_8CDDEACB46F12925 , NATIVE_AF184A8E22CFFC2D , RUST_AF184A8E22CFFC2D , REFERENCE_AF184A8E22CFFC2D , NATIVE_0A56B5B0D5D5E329 , RUST_0A56B5B0D5D5E329 , REFERENCE_0A56B5B0D5D5E329] , } , } ,);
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
