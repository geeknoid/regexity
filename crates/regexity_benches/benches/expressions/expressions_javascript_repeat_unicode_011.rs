//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_011";
regexity::regex!(Native0, "[^\\S]+", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^\\S]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^a-z0-9_!§$()=\\-^°]+", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^a-z0-9_!§$()=\\-^°]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\s{2,}", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\s{2,}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[&<>'\"\\s]+", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[&<>'\"\\s]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[,\\s]+", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[,\\s]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[\\u202a\\u202b\\u202c\\u202d\\u202e\\u2066\\u2067\\u2068\\u2069]+",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[\\u202a\\u202b\\u202c\\u202d\\u202e\\u2066\\u2067\\u2068\\u2069]+",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\S+", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\S+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\W+", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\W+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\s+", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\s+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\w+", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\w+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\d+", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\d+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "[^\\u0009\\u0020-\\u007e\\u0080-\\u00ff]+",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "[^\\u0009\\u0020-\\u007e\\u0080-\\u00ff]+",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^\\w, ]+", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^\\w, ]+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^a-z0-9\\-#=_/@.%]+", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^a-z0-9\\-#=_/@.%]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^\\x20\\t\\r\\n\\f]+", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^\\x20\\t\\r\\n\\f]+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[^a-z0-9$]+", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[^a-z0-9$]+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[^\\x00-\\x2f\\x3a-\\x40\\x5b-\\x60\\x7b-\\x7f]+",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "[^\\x00-\\x2f\\x3a-\\x40\\x5b-\\x60\\x7b-\\x7f]+",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[^\\u0000-\\u0020\\u007F\"'()\\\\]+",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "[^\\u0000-\\u0020\\u007F\"'()\\\\]+",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[\\r\\n\\s\\t]+", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[\\r\\n\\s\\t]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^a-z\\d\\-~]+", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^a-z\\d\\-~]+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ".{1,64}", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ".{1,64}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, ".*", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ".*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s?", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s?", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
static ENTRIES: [support::Entry; 23usize] = [
    support::Entry {
        local: 0usize,
        index: 5971usize,
        id: "7f59c7dcdd3ba0e5",
        pattern: "[^\\S]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/print/index.js",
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
        index: 6069usize,
        id: "83bf0f73273f210c",
        pattern: "[^a-z0-9_!§$()=\\-^°]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
        index: 8369usize,
        id: "861d76d3faf3062e",
        pattern: "\\s{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 5362usize,
        id: "930cda16f00f223e",
        pattern: "[&<>'\"\\s]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/component.ts",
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
        index: 5419usize,
        id: "988af8264ccbde0b",
        pattern: "[,\\s]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/error-message.js",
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
        index: 5782usize,
        id: "a4c5a6ad40b51cca",
        pattern: "[\\u202a\\u202b\\u202c\\u202d\\u202e\\u2066\\u2067\\u2068\\u2069]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 7295usize,
        id: "b182771a08b0dbe9",
        pattern: "\\S+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 7308usize,
        id: "b18fdf1a08bc16fd",
        pattern: "\\W+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/StreamReport.ts",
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
        index: 8292usize,
        id: "b1eef71a090cd449",
        pattern: "\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-self-assign.js",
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
        index: 8384usize,
        id: "b1fcdf1a0918e8dd",
        pattern: "\\w+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/query-selector-all.js",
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
        index: 8011usize,
        id: "b23d5f1a094fa652",
        pattern: "\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/workers/src/cpuCount.js",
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
        index: 6010usize,
        id: "c62e4664fafc6b94",
        pattern: "[^\\u0009\\u0020-\\u007e\\u0080-\\u00ff]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/sanitizeHeaderValue.js",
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
        index: 6013usize,
        id: "c843dc39607b07fd",
        pattern: "[^\\w, ]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/utils/fuzzymatch.js",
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
        index: 6063usize,
        id: "cfa21880457db428",
        pattern: "[^a-z0-9\\-#=_/@.%]+",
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
        index: 6042usize,
        id: "d3e61aca85dbdffc",
        pattern: "[^\\x20\\t\\r\\n\\f]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/var/rnothtmlwhite.js",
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
        index: 6051usize,
        id: "dae79ae6e97e992e",
        pattern: "[^a-z0-9$]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
        index: 6030usize,
        id: "e569c8c525f9ca8b",
        pattern: "[^\\x00-\\x2f\\x3a-\\x40\\x5b-\\x60\\x7b-\\x7f]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 6007usize,
        id: "e65d22bd31a1e531",
        pattern: "[^\\u0000-\\u0020\\u007F\"'()\\\\]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 5711usize,
        id: "ec6c94a967f20a8f",
        pattern: "[\\r\\n\\s\\t]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshot.ts",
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
        index: 6113usize,
        id: "f3adc0abb5b53e3b",
        pattern: "[^a-z\\d\\-~]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 3562usize,
        id: "ab2019c58be54914",
        pattern: ".{1,64}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/crypto.ts",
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
        index: 3413usize,
        id: "07da1607b4a03861",
        pattern: ".*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/common/config.ts",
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
        index: 8335usize,
        id: "b1eeeb1a090cbfe5",
        pattern: "\\s?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/main/front-matter/parse.js",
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
];
mod measurements {
    use super::*;
    fn setup_native_7f59c7dcdd3ba0e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F59C7DCDD3BA0E5,
        GROUP_NAME,
        "count_javascript_s_7f59c7dcdd3ba0e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f59c7dcdd3ba0e5)]
    fn native_7f59c7dcdd3ba0e5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f59c7dcdd3ba0e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f59c7dcdd3ba0e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F59C7DCDD3BA0E5, GROUP_NAME, "count_rust_s_7f59c7dcdd3ba0e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f59c7dcdd3ba0e5)]
    fn rust_7f59c7dcdd3ba0e5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f59c7dcdd3ba0e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f59c7dcdd3ba0e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F59C7DCDD3BA0E5,
        GROUP_NAME,
        "count_rust_s_7f59c7dcdd3ba0e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f59c7dcdd3ba0e5)]
    fn reference_7f59c7dcdd3ba0e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f59c7dcdd3ba0e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83bf0f73273f210c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83BF0F73273F210C,
        GROUP_NAME,
        "count_rust_a_z0_9_83bf0f73273f210c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83bf0f73273f210c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83bf0f73273f210c)]
    fn rust_83bf0f73273f210c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83bf0f73273f210c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83bf0f73273f210c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83BF0F73273F210C,
        GROUP_NAME,
        "count_rust_a_z0_9_83bf0f73273f210c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83bf0f73273f210c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83bf0f73273f210c)]
    fn reference_83bf0f73273f210c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83bf0f73273f210c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_861d76d3faf3062e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_861D76D3FAF3062E,
        GROUP_NAME,
        "count_javascript_s_2_861d76d3faf3062e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::space_run(args = (8usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::alternating(args = (10usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_861d76d3faf3062e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_861d76d3faf3062e)]
    fn native_861d76d3faf3062e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_861d76d3faf3062e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_861d76d3faf3062e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_861D76D3FAF3062E, GROUP_NAME, "count_rust_s_2_861d76d3faf3062e")]
    #[bench::empty(args = (0usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_861d76d3faf3062e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_861d76d3faf3062e)]
    fn rust_861d76d3faf3062e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_861d76d3faf3062e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_861d76d3faf3062e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_861D76D3FAF3062E,
        GROUP_NAME,
        "count_rust_s_2_861d76d3faf3062e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_861d76d3faf3062e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_861d76d3faf3062e)]
    fn reference_861d76d3faf3062e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_861d76d3faf3062e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_930cda16f00f223e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_930CDA16F00F223E,
        GROUP_NAME,
        "count_javascript_s_930cda16f00f223e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_930cda16f00f223e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_930cda16f00f223e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_930cda16f00f223e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_930cda16f00f223e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_930cda16f00f223e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_930cda16f00f223e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_930cda16f00f223e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_930cda16f00f223e)]
    #[bench::space_run(args = (8usize), setup = setup_native_930cda16f00f223e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_930cda16f00f223e)]
    #[bench::alternating(args = (10usize), setup = setup_native_930cda16f00f223e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_930cda16f00f223e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_930cda16f00f223e)]
    fn native_930cda16f00f223e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_930cda16f00f223e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_930cda16f00f223e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_930CDA16F00F223E, GROUP_NAME, "count_rust_s_930cda16f00f223e")]
    #[bench::empty(args = (0usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_930cda16f00f223e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_930cda16f00f223e)]
    fn rust_930cda16f00f223e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_930cda16f00f223e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_930cda16f00f223e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_930CDA16F00F223E,
        GROUP_NAME,
        "count_rust_s_930cda16f00f223e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_930cda16f00f223e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_930cda16f00f223e)]
    fn reference_930cda16f00f223e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_930cda16f00f223e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_988af8264ccbde0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_988AF8264CCBDE0B,
        GROUP_NAME,
        "count_javascript_s_988af8264ccbde0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_988af8264ccbde0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_988af8264ccbde0b)]
    fn native_988af8264ccbde0b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_988af8264ccbde0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_988af8264ccbde0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_988AF8264CCBDE0B, GROUP_NAME, "count_rust_s_988af8264ccbde0b")]
    #[bench::empty(args = (0usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_988af8264ccbde0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_988af8264ccbde0b)]
    fn rust_988af8264ccbde0b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_988af8264ccbde0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_988af8264ccbde0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_988AF8264CCBDE0B,
        GROUP_NAME,
        "count_rust_s_988af8264ccbde0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_988af8264ccbde0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_988af8264ccbde0b)]
    fn reference_988af8264ccbde0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_988af8264ccbde0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4c5a6ad40b51cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4C5A6AD40B51CCA,
        GROUP_NAME,
        "count_rust_u202a_u202b_u202c_u202d_a4c5a6ad40b51cca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4c5a6ad40b51cca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4c5a6ad40b51cca)]
    fn rust_a4c5a6ad40b51cca(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4c5a6ad40b51cca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4c5a6ad40b51cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4C5A6AD40B51CCA,
        GROUP_NAME,
        "count_rust_u202a_u202b_u202c_u202d_a4c5a6ad40b51cca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4c5a6ad40b51cca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4c5a6ad40b51cca)]
    fn reference_a4c5a6ad40b51cca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4c5a6ad40b51cca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b182771a08b0dbe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B182771A08B0DBE9,
        GROUP_NAME,
        "count_javascript_s_b182771a08b0dbe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b182771a08b0dbe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b182771a08b0dbe9)]
    fn native_b182771a08b0dbe9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b182771a08b0dbe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b182771a08b0dbe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B182771A08B0DBE9, GROUP_NAME, "count_rust_s_b182771a08b0dbe9")]
    #[bench::empty(args = (0usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b182771a08b0dbe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b182771a08b0dbe9)]
    fn rust_b182771a08b0dbe9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b182771a08b0dbe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b182771a08b0dbe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B182771A08B0DBE9,
        GROUP_NAME,
        "count_rust_s_b182771a08b0dbe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b182771a08b0dbe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b182771a08b0dbe9)]
    fn reference_b182771a08b0dbe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b182771a08b0dbe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b18fdf1a08bc16fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B18FDF1A08BC16FD,
        GROUP_NAME,
        "count_javascript_w_b18fdf1a08bc16fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b18fdf1a08bc16fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b18fdf1a08bc16fd)]
    fn native_b18fdf1a08bc16fd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b18fdf1a08bc16fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b18fdf1a08bc16fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B18FDF1A08BC16FD, GROUP_NAME, "count_rust_w_b18fdf1a08bc16fd")]
    #[bench::empty(args = (0usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b18fdf1a08bc16fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b18fdf1a08bc16fd)]
    fn rust_b18fdf1a08bc16fd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b18fdf1a08bc16fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b18fdf1a08bc16fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B18FDF1A08BC16FD,
        GROUP_NAME,
        "count_rust_w_b18fdf1a08bc16fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b18fdf1a08bc16fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b18fdf1a08bc16fd)]
    fn reference_b18fdf1a08bc16fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b18fdf1a08bc16fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1eef71a090cd449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1EEF71A090CD449,
        GROUP_NAME,
        "count_javascript_s_b1eef71a090cd449"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1eef71a090cd449)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1eef71a090cd449)]
    fn native_b1eef71a090cd449(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1eef71a090cd449"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1eef71a090cd449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1EEF71A090CD449, GROUP_NAME, "count_rust_s_b1eef71a090cd449")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1eef71a090cd449)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1eef71a090cd449)]
    fn rust_b1eef71a090cd449(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1eef71a090cd449"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1eef71a090cd449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1EEF71A090CD449,
        GROUP_NAME,
        "count_rust_s_b1eef71a090cd449"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1eef71a090cd449)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1eef71a090cd449)]
    fn reference_b1eef71a090cd449(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1eef71a090cd449"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1fcdf1a0918e8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1FCDF1A0918E8DD,
        GROUP_NAME,
        "count_javascript_w_b1fcdf1a0918e8dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1fcdf1a0918e8dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1fcdf1a0918e8dd)]
    fn native_b1fcdf1a0918e8dd(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1fcdf1a0918e8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1fcdf1a0918e8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1FCDF1A0918E8DD, GROUP_NAME, "count_rust_w_b1fcdf1a0918e8dd")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1fcdf1a0918e8dd)]
    fn rust_b1fcdf1a0918e8dd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1fcdf1a0918e8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1fcdf1a0918e8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1FCDF1A0918E8DD,
        GROUP_NAME,
        "count_rust_w_b1fcdf1a0918e8dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1fcdf1a0918e8dd)]
    fn reference_b1fcdf1a0918e8dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1fcdf1a0918e8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b23d5f1a094fa652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B23D5F1A094FA652,
        GROUP_NAME,
        "count_javascript_d_b23d5f1a094fa652"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::space_run(args = (8usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::alternating(args = (10usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b23d5f1a094fa652)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b23d5f1a094fa652)]
    fn native_b23d5f1a094fa652(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b23d5f1a094fa652"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b23d5f1a094fa652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B23D5F1A094FA652, GROUP_NAME, "count_rust_d_b23d5f1a094fa652")]
    #[bench::empty(args = (0usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b23d5f1a094fa652)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b23d5f1a094fa652)]
    fn rust_b23d5f1a094fa652(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b23d5f1a094fa652"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b23d5f1a094fa652(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B23D5F1A094FA652,
        GROUP_NAME,
        "count_rust_d_b23d5f1a094fa652"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b23d5f1a094fa652)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b23d5f1a094fa652)]
    fn reference_b23d5f1a094fa652(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b23d5f1a094fa652"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c62e4664fafc6b94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C62E4664FAFC6B94,
        GROUP_NAME,
        "count_rust_u0009_u0020_u007e_u0080_c62e4664fafc6b94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c62e4664fafc6b94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c62e4664fafc6b94)]
    fn rust_c62e4664fafc6b94(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c62e4664fafc6b94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c62e4664fafc6b94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C62E4664FAFC6B94,
        GROUP_NAME,
        "count_rust_u0009_u0020_u007e_u0080_c62e4664fafc6b94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c62e4664fafc6b94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c62e4664fafc6b94)]
    fn reference_c62e4664fafc6b94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c62e4664fafc6b94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c843dc39607b07fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C843DC39607B07FD,
        GROUP_NAME,
        "count_javascript_w_c843dc39607b07fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c843dc39607b07fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c843dc39607b07fd)]
    fn native_c843dc39607b07fd(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c843dc39607b07fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c843dc39607b07fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C843DC39607B07FD, GROUP_NAME, "count_rust_w_c843dc39607b07fd")]
    #[bench::empty(args = (0usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c843dc39607b07fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c843dc39607b07fd)]
    fn rust_c843dc39607b07fd(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c843dc39607b07fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c843dc39607b07fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C843DC39607B07FD,
        GROUP_NAME,
        "count_rust_w_c843dc39607b07fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c843dc39607b07fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c843dc39607b07fd)]
    fn reference_c843dc39607b07fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c843dc39607b07fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfa21880457db428(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFA21880457DB428,
        GROUP_NAME,
        "count_rust_a_z0_9_cfa21880457db428"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfa21880457db428)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfa21880457db428)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfa21880457db428)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfa21880457db428)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfa21880457db428)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfa21880457db428)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfa21880457db428)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfa21880457db428)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfa21880457db428)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfa21880457db428)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfa21880457db428)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfa21880457db428)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfa21880457db428)]
    fn rust_cfa21880457db428(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfa21880457db428"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfa21880457db428(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFA21880457DB428,
        GROUP_NAME,
        "count_rust_a_z0_9_cfa21880457db428"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfa21880457db428)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfa21880457db428)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfa21880457db428)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfa21880457db428)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfa21880457db428)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfa21880457db428)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfa21880457db428)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfa21880457db428)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfa21880457db428)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfa21880457db428)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfa21880457db428)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfa21880457db428)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfa21880457db428)]
    fn reference_cfa21880457db428(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfa21880457db428"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3e61aca85dbdffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3E61ACA85DBDFFC,
        GROUP_NAME,
        "count_rust_x20_t_r_n_d3e61aca85dbdffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3e61aca85dbdffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3e61aca85dbdffc)]
    fn rust_d3e61aca85dbdffc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3e61aca85dbdffc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3e61aca85dbdffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3E61ACA85DBDFFC,
        GROUP_NAME,
        "count_rust_x20_t_r_n_d3e61aca85dbdffc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3e61aca85dbdffc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3e61aca85dbdffc)]
    fn reference_d3e61aca85dbdffc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3e61aca85dbdffc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dae79ae6e97e992e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAE79AE6E97E992E,
        GROUP_NAME,
        "count_rust_a_z0_9_dae79ae6e97e992e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dae79ae6e97e992e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dae79ae6e97e992e)]
    fn rust_dae79ae6e97e992e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dae79ae6e97e992e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dae79ae6e97e992e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAE79AE6E97E992E,
        GROUP_NAME,
        "count_rust_a_z0_9_dae79ae6e97e992e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dae79ae6e97e992e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dae79ae6e97e992e)]
    fn reference_dae79ae6e97e992e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dae79ae6e97e992e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e569c8c525f9ca8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E569C8C525F9CA8B,
        GROUP_NAME,
        "count_rust_x00_x2f_x3a_x40_e569c8c525f9ca8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e569c8c525f9ca8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e569c8c525f9ca8b)]
    fn rust_e569c8c525f9ca8b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e569c8c525f9ca8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e569c8c525f9ca8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E569C8C525F9CA8B,
        GROUP_NAME,
        "count_rust_x00_x2f_x3a_x40_e569c8c525f9ca8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e569c8c525f9ca8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e569c8c525f9ca8b)]
    fn reference_e569c8c525f9ca8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e569c8c525f9ca8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e65d22bd31a1e531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E65D22BD31A1E531,
        GROUP_NAME,
        "count_rust_u0000_u0020_u007f_e65d22bd31a1e531"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e65d22bd31a1e531)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e65d22bd31a1e531)]
    fn rust_e65d22bd31a1e531(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e65d22bd31a1e531"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e65d22bd31a1e531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E65D22BD31A1E531,
        GROUP_NAME,
        "count_rust_u0000_u0020_u007f_e65d22bd31a1e531"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e65d22bd31a1e531)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e65d22bd31a1e531)]
    fn reference_e65d22bd31a1e531(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e65d22bd31a1e531"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec6c94a967f20a8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC6C94A967F20A8F,
        GROUP_NAME,
        "count_javascript_r_n_s_t_ec6c94a967f20a8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec6c94a967f20a8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec6c94a967f20a8f)]
    fn native_ec6c94a967f20a8f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec6c94a967f20a8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec6c94a967f20a8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC6C94A967F20A8F,
        GROUP_NAME,
        "count_rust_r_n_s_t_ec6c94a967f20a8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec6c94a967f20a8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec6c94a967f20a8f)]
    fn rust_ec6c94a967f20a8f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec6c94a967f20a8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec6c94a967f20a8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC6C94A967F20A8F,
        GROUP_NAME,
        "count_rust_r_n_s_t_ec6c94a967f20a8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec6c94a967f20a8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec6c94a967f20a8f)]
    fn reference_ec6c94a967f20a8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec6c94a967f20a8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3adc0abb5b53e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3ADC0ABB5B53E3B,
        GROUP_NAME,
        "count_javascript_a_z_d_f3adc0abb5b53e3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3adc0abb5b53e3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3adc0abb5b53e3b)]
    fn native_f3adc0abb5b53e3b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3adc0abb5b53e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3adc0abb5b53e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F3ADC0ABB5B53E3B, GROUP_NAME, "count_rust_a_z_d_f3adc0abb5b53e3b")]
    #[bench::empty(args = (0usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3adc0abb5b53e3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3adc0abb5b53e3b)]
    fn rust_f3adc0abb5b53e3b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3adc0abb5b53e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3adc0abb5b53e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3ADC0ABB5B53E3B,
        GROUP_NAME,
        "count_rust_a_z_d_f3adc0abb5b53e3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3adc0abb5b53e3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3adc0abb5b53e3b)]
    fn reference_f3adc0abb5b53e3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3adc0abb5b53e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab2019c58be54914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB2019C58BE54914,
        GROUP_NAME,
        "count_javascript_1_64_ab2019c58be54914"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab2019c58be54914)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab2019c58be54914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab2019c58be54914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab2019c58be54914)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab2019c58be54914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab2019c58be54914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab2019c58be54914)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab2019c58be54914)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab2019c58be54914)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab2019c58be54914)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab2019c58be54914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab2019c58be54914)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab2019c58be54914)]
    fn native_ab2019c58be54914(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab2019c58be54914"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab2019c58be54914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AB2019C58BE54914, GROUP_NAME, "count_rust_1_64_ab2019c58be54914")]
    #[bench::empty(args = (0usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab2019c58be54914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab2019c58be54914)]
    fn rust_ab2019c58be54914(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab2019c58be54914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab2019c58be54914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB2019C58BE54914,
        GROUP_NAME,
        "count_rust_1_64_ab2019c58be54914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab2019c58be54914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab2019c58be54914)]
    fn reference_ab2019c58be54914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab2019c58be54914"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07da1607b4a03861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07DA1607B4A03861,
        GROUP_NAME,
        "count_javascript_pattern_07da1607b4a03861"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07da1607b4a03861)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07da1607b4a03861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07da1607b4a03861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07da1607b4a03861)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07da1607b4a03861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07da1607b4a03861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07da1607b4a03861)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07da1607b4a03861)]
    #[bench::space_run(args = (8usize), setup = setup_native_07da1607b4a03861)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07da1607b4a03861)]
    #[bench::alternating(args = (10usize), setup = setup_native_07da1607b4a03861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07da1607b4a03861)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07da1607b4a03861)]
    fn native_07da1607b4a03861(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07da1607b4a03861"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07da1607b4a03861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07DA1607B4A03861,
        GROUP_NAME,
        "count_rust_pattern_07da1607b4a03861"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07da1607b4a03861)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07da1607b4a03861)]
    fn rust_07da1607b4a03861(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07da1607b4a03861"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07da1607b4a03861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07DA1607B4A03861,
        GROUP_NAME,
        "count_rust_pattern_07da1607b4a03861"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07da1607b4a03861)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07da1607b4a03861)]
    fn reference_07da1607b4a03861(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07da1607b4a03861"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1eeeb1a090cbfe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1EEEB1A090CBFE5,
        GROUP_NAME,
        "count_javascript_s_b1eeeb1a090cbfe5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1eeeb1a090cbfe5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1eeeb1a090cbfe5)]
    fn native_b1eeeb1a090cbfe5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1eeeb1a090cbfe5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1eeeb1a090cbfe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1EEEB1A090CBFE5, GROUP_NAME, "count_rust_s_b1eeeb1a090cbfe5")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1eeeb1a090cbfe5)]
    fn rust_b1eeeb1a090cbfe5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1eeeb1a090cbfe5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1eeeb1a090cbfe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1EEEB1A090CBFE5,
        GROUP_NAME,
        "count_rust_s_b1eeeb1a090cbfe5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1eeeb1a090cbfe5)]
    fn reference_b1eeeb1a090cbfe5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1eeeb1a090cbfe5"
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
                criterion::BenchmarkId::new(NATIVE_7F59C7DCDD3BA0E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f59c7dcdd3ba0e5(regime);
                    bencher.iter(|| native_7f59c7dcdd3ba0e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F59C7DCDD3BA0E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f59c7dcdd3ba0e5(regime);
                    bencher.iter(|| rust_7f59c7dcdd3ba0e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F59C7DCDD3BA0E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f59c7dcdd3ba0e5(regime);
                    bencher.iter(|| reference_7f59c7dcdd3ba0e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83BF0F73273F210C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83bf0f73273f210c(regime);
                    bencher.iter(|| rust_83bf0f73273f210c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83BF0F73273F210C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83bf0f73273f210c(regime);
                    bencher.iter(|| reference_83bf0f73273f210c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_861D76D3FAF3062E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_861d76d3faf3062e(regime);
                    bencher.iter(|| native_861d76d3faf3062e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_861D76D3FAF3062E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_861d76d3faf3062e(regime);
                    bencher.iter(|| rust_861d76d3faf3062e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_861D76D3FAF3062E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_861d76d3faf3062e(regime);
                    bencher.iter(|| reference_861d76d3faf3062e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_930CDA16F00F223E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_930cda16f00f223e(regime);
                    bencher.iter(|| native_930cda16f00f223e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_930CDA16F00F223E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_930cda16f00f223e(regime);
                    bencher.iter(|| rust_930cda16f00f223e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_930CDA16F00F223E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_930cda16f00f223e(regime);
                    bencher.iter(|| reference_930cda16f00f223e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_988AF8264CCBDE0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_988af8264ccbde0b(regime);
                    bencher.iter(|| native_988af8264ccbde0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_988AF8264CCBDE0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_988af8264ccbde0b(regime);
                    bencher.iter(|| rust_988af8264ccbde0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_988AF8264CCBDE0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_988af8264ccbde0b(regime);
                    bencher.iter(|| reference_988af8264ccbde0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4C5A6AD40B51CCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4c5a6ad40b51cca(regime);
                    bencher.iter(|| rust_a4c5a6ad40b51cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4C5A6AD40B51CCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4c5a6ad40b51cca(regime);
                    bencher.iter(|| reference_a4c5a6ad40b51cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B182771A08B0DBE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b182771a08b0dbe9(regime);
                    bencher.iter(|| native_b182771a08b0dbe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B182771A08B0DBE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b182771a08b0dbe9(regime);
                    bencher.iter(|| rust_b182771a08b0dbe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B182771A08B0DBE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b182771a08b0dbe9(regime);
                    bencher.iter(|| reference_b182771a08b0dbe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B18FDF1A08BC16FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b18fdf1a08bc16fd(regime);
                    bencher.iter(|| native_b18fdf1a08bc16fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B18FDF1A08BC16FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b18fdf1a08bc16fd(regime);
                    bencher.iter(|| rust_b18fdf1a08bc16fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B18FDF1A08BC16FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b18fdf1a08bc16fd(regime);
                    bencher.iter(|| reference_b18fdf1a08bc16fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1EEF71A090CD449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1eef71a090cd449(regime);
                    bencher.iter(|| native_b1eef71a090cd449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1EEF71A090CD449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1eef71a090cd449(regime);
                    bencher.iter(|| rust_b1eef71a090cd449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1EEF71A090CD449.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1eef71a090cd449(regime);
                    bencher.iter(|| reference_b1eef71a090cd449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1FCDF1A0918E8DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1fcdf1a0918e8dd(regime);
                    bencher.iter(|| native_b1fcdf1a0918e8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1FCDF1A0918E8DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1fcdf1a0918e8dd(regime);
                    bencher.iter(|| rust_b1fcdf1a0918e8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1FCDF1A0918E8DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1fcdf1a0918e8dd(regime);
                    bencher.iter(|| reference_b1fcdf1a0918e8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B23D5F1A094FA652.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b23d5f1a094fa652(regime);
                    bencher.iter(|| native_b23d5f1a094fa652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B23D5F1A094FA652.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b23d5f1a094fa652(regime);
                    bencher.iter(|| rust_b23d5f1a094fa652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B23D5F1A094FA652.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b23d5f1a094fa652(regime);
                    bencher.iter(|| reference_b23d5f1a094fa652(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C62E4664FAFC6B94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c62e4664fafc6b94(regime);
                    bencher.iter(|| rust_c62e4664fafc6b94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C62E4664FAFC6B94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c62e4664fafc6b94(regime);
                    bencher.iter(|| reference_c62e4664fafc6b94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C843DC39607B07FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c843dc39607b07fd(regime);
                    bencher.iter(|| native_c843dc39607b07fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C843DC39607B07FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c843dc39607b07fd(regime);
                    bencher.iter(|| rust_c843dc39607b07fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C843DC39607B07FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c843dc39607b07fd(regime);
                    bencher.iter(|| reference_c843dc39607b07fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFA21880457DB428.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfa21880457db428(regime);
                    bencher.iter(|| rust_cfa21880457db428(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFA21880457DB428.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfa21880457db428(regime);
                    bencher.iter(|| reference_cfa21880457db428(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3E61ACA85DBDFFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3e61aca85dbdffc(regime);
                    bencher.iter(|| rust_d3e61aca85dbdffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3E61ACA85DBDFFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3e61aca85dbdffc(regime);
                    bencher.iter(|| reference_d3e61aca85dbdffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAE79AE6E97E992E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dae79ae6e97e992e(regime);
                    bencher.iter(|| rust_dae79ae6e97e992e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAE79AE6E97E992E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dae79ae6e97e992e(regime);
                    bencher.iter(|| reference_dae79ae6e97e992e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E569C8C525F9CA8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e569c8c525f9ca8b(regime);
                    bencher.iter(|| rust_e569c8c525f9ca8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E569C8C525F9CA8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e569c8c525f9ca8b(regime);
                    bencher.iter(|| reference_e569c8c525f9ca8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E65D22BD31A1E531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e65d22bd31a1e531(regime);
                    bencher.iter(|| rust_e65d22bd31a1e531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E65D22BD31A1E531.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e65d22bd31a1e531(regime);
                    bencher.iter(|| reference_e65d22bd31a1e531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC6C94A967F20A8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec6c94a967f20a8f(regime);
                    bencher.iter(|| native_ec6c94a967f20a8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC6C94A967F20A8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec6c94a967f20a8f(regime);
                    bencher.iter(|| rust_ec6c94a967f20a8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC6C94A967F20A8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec6c94a967f20a8f(regime);
                    bencher.iter(|| reference_ec6c94a967f20a8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3ADC0ABB5B53E3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3adc0abb5b53e3b(regime);
                    bencher.iter(|| native_f3adc0abb5b53e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3ADC0ABB5B53E3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3adc0abb5b53e3b(regime);
                    bencher.iter(|| rust_f3adc0abb5b53e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3ADC0ABB5B53E3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3adc0abb5b53e3b(regime);
                    bencher.iter(|| reference_f3adc0abb5b53e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB2019C58BE54914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab2019c58be54914(regime);
                    bencher.iter(|| native_ab2019c58be54914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB2019C58BE54914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab2019c58be54914(regime);
                    bencher.iter(|| rust_ab2019c58be54914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB2019C58BE54914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab2019c58be54914(regime);
                    bencher.iter(|| reference_ab2019c58be54914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07DA1607B4A03861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07da1607b4a03861(regime);
                    bencher.iter(|| native_07da1607b4a03861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07DA1607B4A03861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07da1607b4a03861(regime);
                    bencher.iter(|| rust_07da1607b4a03861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07DA1607B4A03861.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07da1607b4a03861(regime);
                    bencher.iter(|| reference_07da1607b4a03861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1EEEB1A090CBFE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1eeeb1a090cbfe5(regime);
                    bencher.iter(|| native_b1eeeb1a090cbfe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1EEEB1A090CBFE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1eeeb1a090cbfe5(regime);
                    bencher.iter(|| rust_b1eeeb1a090cbfe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1EEEB1A090CBFE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1eeeb1a090cbfe5(regime);
                    bencher.iter(|| reference_b1eeeb1a090cbfe5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7F59C7DCDD3BA0E5 , RUST_7F59C7DCDD3BA0E5 , REFERENCE_7F59C7DCDD3BA0E5 , RUST_83BF0F73273F210C , REFERENCE_83BF0F73273F210C , NATIVE_861D76D3FAF3062E , RUST_861D76D3FAF3062E , REFERENCE_861D76D3FAF3062E , NATIVE_930CDA16F00F223E , RUST_930CDA16F00F223E , REFERENCE_930CDA16F00F223E , NATIVE_988AF8264CCBDE0B , RUST_988AF8264CCBDE0B , REFERENCE_988AF8264CCBDE0B , RUST_A4C5A6AD40B51CCA , REFERENCE_A4C5A6AD40B51CCA , NATIVE_B182771A08B0DBE9 , RUST_B182771A08B0DBE9 , REFERENCE_B182771A08B0DBE9 , NATIVE_B18FDF1A08BC16FD , RUST_B18FDF1A08BC16FD , REFERENCE_B18FDF1A08BC16FD , NATIVE_B1EEF71A090CD449 , RUST_B1EEF71A090CD449 , REFERENCE_B1EEF71A090CD449 , NATIVE_B1FCDF1A0918E8DD , RUST_B1FCDF1A0918E8DD , REFERENCE_B1FCDF1A0918E8DD , NATIVE_B23D5F1A094FA652 , RUST_B23D5F1A094FA652 , REFERENCE_B23D5F1A094FA652 , RUST_C62E4664FAFC6B94 , REFERENCE_C62E4664FAFC6B94 , NATIVE_C843DC39607B07FD , RUST_C843DC39607B07FD , REFERENCE_C843DC39607B07FD , RUST_CFA21880457DB428 , REFERENCE_CFA21880457DB428 , RUST_D3E61ACA85DBDFFC , REFERENCE_D3E61ACA85DBDFFC , RUST_DAE79AE6E97E992E , REFERENCE_DAE79AE6E97E992E , RUST_E569C8C525F9CA8B , REFERENCE_E569C8C525F9CA8B , RUST_E65D22BD31A1E531 , REFERENCE_E65D22BD31A1E531 , NATIVE_EC6C94A967F20A8F , RUST_EC6C94A967F20A8F , REFERENCE_EC6C94A967F20A8F , NATIVE_F3ADC0ABB5B53E3B , RUST_F3ADC0ABB5B53E3B , REFERENCE_F3ADC0ABB5B53E3B , NATIVE_AB2019C58BE54914 , RUST_AB2019C58BE54914 , REFERENCE_AB2019C58BE54914 , NATIVE_07DA1607B4A03861 , RUST_07DA1607B4A03861 , REFERENCE_07DA1607B4A03861 , NATIVE_B1EEEB1A090CBFE5 , RUST_B1EEEB1A090CBFE5 , REFERENCE_B1EEEB1A090CBFE5] , } , } ,);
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
