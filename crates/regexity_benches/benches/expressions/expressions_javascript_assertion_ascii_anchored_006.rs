//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_006";
regexity::regex!(Native0, "\\^\\{\\}$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\^\\{\\}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\.map$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.map$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "-\\*$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "-\\*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\)$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\/$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\/$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\.$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\.$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\]$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\]$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\\\$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\\\$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\n$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\n$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "-from$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "-from$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, " hook$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, " hook$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Controls$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Controls$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "-exec$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "-exec$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\n\\\\ No newline at end of file\\n$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\n\\\\ No newline at end of file\\n$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.wasm$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.wasm$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Effect$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Effect$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "NodeMaterial$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "NodeMaterial$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\.sha256sum$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\.sha256sum$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "Pass$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Pass$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\.mjs$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\.mjs$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Geometry$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Geometry$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\$\\{$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\$\\{$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\.zip$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\.zip$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "Promise$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "Promise$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\/index\\.html$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\/index\\.html$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ", $", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ", $", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\n\\nsource$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\n\\nsource$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "-runtime$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "-runtime$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "HTML$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "HTML$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\[\\]$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\[\\]$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\.ts$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\.ts$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "@vite\\/client$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "@vite\\/client$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7563usize,
        id: "a6f09018dc932217",
        pattern: "\\^\\{\\}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/git-resolver/src/index.ts",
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
        index: 6746usize,
        id: "aafb0db6c79a7d51",
        pattern: "\\.map$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/transform.ts",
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
        index: 3372usize,
        id: "ab399d8eb1e2cc42",
        pattern: "-\\*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/apply.ts",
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
        index: 6549usize,
        id: "b137741a0870eb56",
        pattern: "\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/path/src/index.ts",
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
        index: 6798usize,
        id: "b13e801a08771e68",
        pattern: "\\/$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/verify-signatures.js",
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
        index: 6591usize,
        id: "b141e61a087a0191",
        pattern: "\\.$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-loss-of-precision.js",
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
        index: 7557usize,
        id: "b17b741a08aab822",
        pattern: "\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 7465usize,
        id: "b17ed21a08ad8db3",
        pattern: "\\\\$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/parser-glimmer.js",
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
        index: 8061usize,
        id: "b21b661a0932cbd1",
        pattern: "\\n$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 3395usize,
        id: "b30dcbadff01bfe4",
        pattern: "-from$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/components/Transition.ts",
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
        index: 232usize,
        id: "b77e8fa2aab082a4",
        pattern: " hook$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-core/src/apiLifecycle.ts",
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
        index: 4783usize,
        id: "c276bf255afa84c9",
        pattern: "Controls$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 3394usize,
        id: "c6d86fa0ea964a9f",
        pattern: "-exec$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/store/controller/src/storeController/prune.ts",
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
        index: 8084usize,
        id: "ce426ed05d00ad83",
        pattern: "\\n\\\\ No newline at end of file\\n$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/patching/commands/src/patchCommit.ts",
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
        index: 6783usize,
        id: "cf656ef8c553fce1",
        pattern: "\\.wasm$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 4819usize,
        id: "d00504afa47113f0",
        pattern: "Effect$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 5025usize,
        id: "d013373f54cba094",
        pattern: "NodeMaterial$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 6769usize,
        id: "d30b9e84fabcf8ed",
        pattern: "\\.sha256sum$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/deno-resolver/src/index.ts",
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
        index: 5072usize,
        id: "d35d070e17cd6134",
        pattern: "Pass$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 6750usize,
        id: "d65466b6e02ab363",
        pattern: "\\.mjs$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 4862usize,
        id: "d6d12cb13dc9722f",
        pattern: "Geometry$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 6303usize,
        id: "db17f8f7b1024044",
        pattern: "\\$\\{$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/keyword-spacing.js",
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
        index: 6791usize,
        id: "deccc452882bcec6",
        pattern: "\\.zip$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/bun-resolver/src/index.ts",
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
        index: 5089usize,
        id: "e1e3d8e1b944ff12",
        pattern: "Promise$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-fslib/sources/patchFs/patchFs.ts",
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
        index: 6887usize,
        id: "e6a1d456611c208d",
        pattern: "\\/index\\.html$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/fetch/fetch-state.ts",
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
        index: 3263usize,
        id: "e7308217e30bf74f",
        pattern: ", $",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/compileScript.ts",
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
        index: 8087usize,
        id: "ed92f0ffcccf4c34",
        pattern: "\\n\\nsource$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/yaml.ts",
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
        index: 3405usize,
        id: "ef76d64e910f87f8",
        pattern: "-runtime$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/scripts/dev.js",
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
        index: 4873usize,
        id: "f4c1ba3c56cbe43c",
        pattern: "HTML$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/core.js",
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
        index: 7423usize,
        id: "f638acfe08f8875d",
        pattern: "\\[\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/serialize.js",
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
        index: 6776usize,
        id: "f69418a517d57096",
        pattern: "\\.ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/type-parameters.js",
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
        index: 4582usize,
        id: "f86edf5dcfbcbcf1",
        pattern: "@vite\\/client$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/client/client.ts",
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
    fn setup_rust_a6f09018dc932217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6F09018DC932217,
        GROUP_NAME,
        "count_rust_pattern_a6f09018dc932217"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6f09018dc932217)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6f09018dc932217)]
    fn rust_a6f09018dc932217(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6f09018dc932217"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6f09018dc932217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6F09018DC932217,
        GROUP_NAME,
        "count_rust_pattern_a6f09018dc932217"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6f09018dc932217)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6f09018dc932217)]
    fn reference_a6f09018dc932217(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6f09018dc932217"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aafb0db6c79a7d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AAFB0DB6C79A7D51, GROUP_NAME, "count_rust_map_aafb0db6c79a7d51")]
    #[bench::empty(args = (0usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aafb0db6c79a7d51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aafb0db6c79a7d51)]
    fn rust_aafb0db6c79a7d51(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aafb0db6c79a7d51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aafb0db6c79a7d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAFB0DB6C79A7D51,
        GROUP_NAME,
        "count_rust_map_aafb0db6c79a7d51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aafb0db6c79a7d51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aafb0db6c79a7d51)]
    fn reference_aafb0db6c79a7d51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aafb0db6c79a7d51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab399d8eb1e2cc42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB399D8EB1E2CC42,
        GROUP_NAME,
        "count_rust_pattern_ab399d8eb1e2cc42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab399d8eb1e2cc42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab399d8eb1e2cc42)]
    fn rust_ab399d8eb1e2cc42(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab399d8eb1e2cc42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab399d8eb1e2cc42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB399D8EB1E2CC42,
        GROUP_NAME,
        "count_rust_pattern_ab399d8eb1e2cc42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab399d8eb1e2cc42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab399d8eb1e2cc42)]
    fn reference_ab399d8eb1e2cc42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab399d8eb1e2cc42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b137741a0870eb56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B137741A0870EB56,
        GROUP_NAME,
        "count_rust_pattern_b137741a0870eb56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b137741a0870eb56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b137741a0870eb56)]
    fn rust_b137741a0870eb56(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b137741a0870eb56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b137741a0870eb56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B137741A0870EB56,
        GROUP_NAME,
        "count_rust_pattern_b137741a0870eb56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b137741a0870eb56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b137741a0870eb56)]
    fn reference_b137741a0870eb56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b137741a0870eb56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b13e801a08771e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B13E801A08771E68,
        GROUP_NAME,
        "count_rust_pattern_b13e801a08771e68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b13e801a08771e68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b13e801a08771e68)]
    fn rust_b13e801a08771e68(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b13e801a08771e68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b13e801a08771e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B13E801A08771E68,
        GROUP_NAME,
        "count_rust_pattern_b13e801a08771e68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b13e801a08771e68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b13e801a08771e68)]
    fn reference_b13e801a08771e68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b13e801a08771e68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b141e61a087a0191(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B141E61A087A0191,
        GROUP_NAME,
        "count_rust_pattern_b141e61a087a0191"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b141e61a087a0191)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b141e61a087a0191)]
    fn rust_b141e61a087a0191(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b141e61a087a0191"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b141e61a087a0191(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B141E61A087A0191,
        GROUP_NAME,
        "count_rust_pattern_b141e61a087a0191"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b141e61a087a0191)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b141e61a087a0191)]
    fn reference_b141e61a087a0191(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b141e61a087a0191"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17b741a08aab822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17B741A08AAB822,
        GROUP_NAME,
        "count_rust_pattern_b17b741a08aab822"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17b741a08aab822)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17b741a08aab822)]
    fn rust_b17b741a08aab822(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17b741a08aab822"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17b741a08aab822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17B741A08AAB822,
        GROUP_NAME,
        "count_rust_pattern_b17b741a08aab822"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17b741a08aab822)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17b741a08aab822)]
    fn reference_b17b741a08aab822(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17b741a08aab822"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b17ed21a08ad8db3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B17ED21A08AD8DB3,
        GROUP_NAME,
        "count_rust_pattern_b17ed21a08ad8db3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b17ed21a08ad8db3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b17ed21a08ad8db3)]
    fn rust_b17ed21a08ad8db3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b17ed21a08ad8db3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b17ed21a08ad8db3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B17ED21A08AD8DB3,
        GROUP_NAME,
        "count_rust_pattern_b17ed21a08ad8db3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b17ed21a08ad8db3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b17ed21a08ad8db3)]
    fn reference_b17ed21a08ad8db3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b17ed21a08ad8db3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b21b661a0932cbd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B21B661A0932CBD1, GROUP_NAME, "count_rust_n_b21b661a0932cbd1")]
    #[bench::empty(args = (0usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b21b661a0932cbd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b21b661a0932cbd1)]
    fn rust_b21b661a0932cbd1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b21b661a0932cbd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b21b661a0932cbd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B21B661A0932CBD1,
        GROUP_NAME,
        "count_rust_n_b21b661a0932cbd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b21b661a0932cbd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b21b661a0932cbd1)]
    fn reference_b21b661a0932cbd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b21b661a0932cbd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b30dcbadff01bfe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B30DCBADFF01BFE4, GROUP_NAME, "count_rust_from_b30dcbadff01bfe4")]
    #[bench::empty(args = (0usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b30dcbadff01bfe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b30dcbadff01bfe4)]
    fn rust_b30dcbadff01bfe4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b30dcbadff01bfe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b30dcbadff01bfe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B30DCBADFF01BFE4,
        GROUP_NAME,
        "count_rust_from_b30dcbadff01bfe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b30dcbadff01bfe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b30dcbadff01bfe4)]
    fn reference_b30dcbadff01bfe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b30dcbadff01bfe4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b77e8fa2aab082a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B77E8FA2AAB082A4, GROUP_NAME, "count_rust_hook_b77e8fa2aab082a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b77e8fa2aab082a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b77e8fa2aab082a4)]
    fn rust_b77e8fa2aab082a4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b77e8fa2aab082a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b77e8fa2aab082a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B77E8FA2AAB082A4,
        GROUP_NAME,
        "count_rust_hook_b77e8fa2aab082a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b77e8fa2aab082a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b77e8fa2aab082a4)]
    fn reference_b77e8fa2aab082a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b77e8fa2aab082a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c276bf255afa84c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C276BF255AFA84C9,
        GROUP_NAME,
        "count_rust_controls_c276bf255afa84c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c276bf255afa84c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c276bf255afa84c9)]
    fn rust_c276bf255afa84c9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c276bf255afa84c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c276bf255afa84c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C276BF255AFA84C9,
        GROUP_NAME,
        "count_rust_controls_c276bf255afa84c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c276bf255afa84c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c276bf255afa84c9)]
    fn reference_c276bf255afa84c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c276bf255afa84c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d86fa0ea964a9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6D86FA0EA964A9F, GROUP_NAME, "count_rust_exec_c6d86fa0ea964a9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d86fa0ea964a9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d86fa0ea964a9f)]
    fn rust_c6d86fa0ea964a9f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d86fa0ea964a9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d86fa0ea964a9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D86FA0EA964A9F,
        GROUP_NAME,
        "count_rust_exec_c6d86fa0ea964a9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d86fa0ea964a9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d86fa0ea964a9f)]
    fn reference_c6d86fa0ea964a9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d86fa0ea964a9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce426ed05d00ad83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE426ED05D00AD83,
        GROUP_NAME,
        "count_rust_n_no_newline_at_ce426ed05d00ad83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce426ed05d00ad83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce426ed05d00ad83)]
    fn rust_ce426ed05d00ad83(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce426ed05d00ad83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce426ed05d00ad83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE426ED05D00AD83,
        GROUP_NAME,
        "count_rust_n_no_newline_at_ce426ed05d00ad83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce426ed05d00ad83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce426ed05d00ad83)]
    fn reference_ce426ed05d00ad83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce426ed05d00ad83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf656ef8c553fce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF656EF8C553FCE1, GROUP_NAME, "count_rust_wasm_cf656ef8c553fce1")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf656ef8c553fce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf656ef8c553fce1)]
    fn rust_cf656ef8c553fce1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf656ef8c553fce1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf656ef8c553fce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF656EF8C553FCE1,
        GROUP_NAME,
        "count_rust_wasm_cf656ef8c553fce1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf656ef8c553fce1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf656ef8c553fce1)]
    fn reference_cf656ef8c553fce1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf656ef8c553fce1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d00504afa47113f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D00504AFA47113F0,
        GROUP_NAME,
        "count_rust_effect_d00504afa47113f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d00504afa47113f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d00504afa47113f0)]
    fn rust_d00504afa47113f0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d00504afa47113f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d00504afa47113f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D00504AFA47113F0,
        GROUP_NAME,
        "count_rust_effect_d00504afa47113f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d00504afa47113f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d00504afa47113f0)]
    fn reference_d00504afa47113f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d00504afa47113f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d013373f54cba094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D013373F54CBA094,
        GROUP_NAME,
        "count_rust_nodematerial_d013373f54cba094"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d013373f54cba094)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d013373f54cba094)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d013373f54cba094)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d013373f54cba094)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d013373f54cba094)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d013373f54cba094)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d013373f54cba094)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d013373f54cba094)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d013373f54cba094)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d013373f54cba094)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d013373f54cba094)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d013373f54cba094)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d013373f54cba094)]
    fn rust_d013373f54cba094(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d013373f54cba094"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d013373f54cba094(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D013373F54CBA094,
        GROUP_NAME,
        "count_rust_nodematerial_d013373f54cba094"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d013373f54cba094)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d013373f54cba094)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d013373f54cba094)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d013373f54cba094)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d013373f54cba094)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d013373f54cba094)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d013373f54cba094)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d013373f54cba094)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d013373f54cba094)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d013373f54cba094)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d013373f54cba094)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d013373f54cba094)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d013373f54cba094)]
    fn reference_d013373f54cba094(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d013373f54cba094"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d30b9e84fabcf8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D30B9E84FABCF8ED,
        GROUP_NAME,
        "count_rust_sha256sum_d30b9e84fabcf8ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d30b9e84fabcf8ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d30b9e84fabcf8ed)]
    fn rust_d30b9e84fabcf8ed(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d30b9e84fabcf8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d30b9e84fabcf8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D30B9E84FABCF8ED,
        GROUP_NAME,
        "count_rust_sha256sum_d30b9e84fabcf8ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d30b9e84fabcf8ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d30b9e84fabcf8ed)]
    fn reference_d30b9e84fabcf8ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d30b9e84fabcf8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d35d070e17cd6134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D35D070E17CD6134, GROUP_NAME, "count_rust_pass_d35d070e17cd6134")]
    #[bench::empty(args = (0usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d35d070e17cd6134)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d35d070e17cd6134)]
    fn rust_d35d070e17cd6134(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d35d070e17cd6134"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d35d070e17cd6134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D35D070E17CD6134,
        GROUP_NAME,
        "count_rust_pass_d35d070e17cd6134"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d35d070e17cd6134)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d35d070e17cd6134)]
    fn reference_d35d070e17cd6134(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d35d070e17cd6134"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d65466b6e02ab363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D65466B6E02AB363, GROUP_NAME, "count_rust_mjs_d65466b6e02ab363")]
    #[bench::empty(args = (0usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d65466b6e02ab363)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d65466b6e02ab363)]
    fn rust_d65466b6e02ab363(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d65466b6e02ab363"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d65466b6e02ab363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D65466B6E02AB363,
        GROUP_NAME,
        "count_rust_mjs_d65466b6e02ab363"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d65466b6e02ab363)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d65466b6e02ab363)]
    fn reference_d65466b6e02ab363(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d65466b6e02ab363"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6d12cb13dc9722f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6D12CB13DC9722F,
        GROUP_NAME,
        "count_rust_geometry_d6d12cb13dc9722f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6d12cb13dc9722f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6d12cb13dc9722f)]
    fn rust_d6d12cb13dc9722f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6d12cb13dc9722f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6d12cb13dc9722f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6D12CB13DC9722F,
        GROUP_NAME,
        "count_rust_geometry_d6d12cb13dc9722f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6d12cb13dc9722f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6d12cb13dc9722f)]
    fn reference_d6d12cb13dc9722f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6d12cb13dc9722f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db17f8f7b1024044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB17F8F7B1024044,
        GROUP_NAME,
        "count_rust_pattern_db17f8f7b1024044"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db17f8f7b1024044)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db17f8f7b1024044)]
    fn rust_db17f8f7b1024044(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db17f8f7b1024044"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db17f8f7b1024044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB17F8F7B1024044,
        GROUP_NAME,
        "count_rust_pattern_db17f8f7b1024044"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db17f8f7b1024044)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db17f8f7b1024044)]
    fn reference_db17f8f7b1024044(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db17f8f7b1024044"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_deccc452882bcec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DECCC452882BCEC6, GROUP_NAME, "count_rust_zip_deccc452882bcec6")]
    #[bench::empty(args = (0usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_deccc452882bcec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_deccc452882bcec6)]
    fn rust_deccc452882bcec6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_deccc452882bcec6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_deccc452882bcec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DECCC452882BCEC6,
        GROUP_NAME,
        "count_rust_zip_deccc452882bcec6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_deccc452882bcec6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_deccc452882bcec6)]
    fn reference_deccc452882bcec6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_deccc452882bcec6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1e3d8e1b944ff12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1E3D8E1B944FF12,
        GROUP_NAME,
        "count_rust_promise_e1e3d8e1b944ff12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1e3d8e1b944ff12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1e3d8e1b944ff12)]
    fn rust_e1e3d8e1b944ff12(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1e3d8e1b944ff12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1e3d8e1b944ff12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1E3D8E1B944FF12,
        GROUP_NAME,
        "count_rust_promise_e1e3d8e1b944ff12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1e3d8e1b944ff12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1e3d8e1b944ff12)]
    fn reference_e1e3d8e1b944ff12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1e3d8e1b944ff12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6a1d456611c208d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6A1D456611C208D,
        GROUP_NAME,
        "count_rust_index_html_e6a1d456611c208d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6a1d456611c208d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6a1d456611c208d)]
    fn rust_e6a1d456611c208d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6a1d456611c208d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6a1d456611c208d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6A1D456611C208D,
        GROUP_NAME,
        "count_rust_index_html_e6a1d456611c208d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6a1d456611c208d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6a1d456611c208d)]
    fn reference_e6a1d456611c208d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6a1d456611c208d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7308217e30bf74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7308217E30BF74F,
        GROUP_NAME,
        "count_rust_pattern_e7308217e30bf74f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7308217e30bf74f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7308217e30bf74f)]
    fn rust_e7308217e30bf74f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7308217e30bf74f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7308217e30bf74f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7308217E30BF74F,
        GROUP_NAME,
        "count_rust_pattern_e7308217e30bf74f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7308217e30bf74f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7308217e30bf74f)]
    fn reference_e7308217e30bf74f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7308217e30bf74f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed92f0ffcccf4c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED92F0FFCCCF4C34,
        GROUP_NAME,
        "count_rust_n_nsource_ed92f0ffcccf4c34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed92f0ffcccf4c34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed92f0ffcccf4c34)]
    fn rust_ed92f0ffcccf4c34(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed92f0ffcccf4c34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed92f0ffcccf4c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED92F0FFCCCF4C34,
        GROUP_NAME,
        "count_rust_n_nsource_ed92f0ffcccf4c34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed92f0ffcccf4c34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed92f0ffcccf4c34)]
    fn reference_ed92f0ffcccf4c34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed92f0ffcccf4c34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef76d64e910f87f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF76D64E910F87F8,
        GROUP_NAME,
        "count_rust_runtime_ef76d64e910f87f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef76d64e910f87f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef76d64e910f87f8)]
    fn rust_ef76d64e910f87f8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef76d64e910f87f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef76d64e910f87f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF76D64E910F87F8,
        GROUP_NAME,
        "count_rust_runtime_ef76d64e910f87f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef76d64e910f87f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef76d64e910f87f8)]
    fn reference_ef76d64e910f87f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef76d64e910f87f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4c1ba3c56cbe43c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F4C1BA3C56CBE43C, GROUP_NAME, "count_rust_html_f4c1ba3c56cbe43c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4c1ba3c56cbe43c)]
    fn rust_f4c1ba3c56cbe43c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4c1ba3c56cbe43c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4c1ba3c56cbe43c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4C1BA3C56CBE43C,
        GROUP_NAME,
        "count_rust_html_f4c1ba3c56cbe43c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4c1ba3c56cbe43c)]
    fn reference_f4c1ba3c56cbe43c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4c1ba3c56cbe43c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f638acfe08f8875d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F638ACFE08F8875D,
        GROUP_NAME,
        "count_rust_pattern_f638acfe08f8875d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f638acfe08f8875d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f638acfe08f8875d)]
    fn rust_f638acfe08f8875d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f638acfe08f8875d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f638acfe08f8875d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F638ACFE08F8875D,
        GROUP_NAME,
        "count_rust_pattern_f638acfe08f8875d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f638acfe08f8875d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f638acfe08f8875d)]
    fn reference_f638acfe08f8875d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f638acfe08f8875d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f69418a517d57096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F69418A517D57096, GROUP_NAME, "count_rust_ts_f69418a517d57096")]
    #[bench::empty(args = (0usize), setup = setup_rust_f69418a517d57096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f69418a517d57096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f69418a517d57096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f69418a517d57096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f69418a517d57096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f69418a517d57096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f69418a517d57096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f69418a517d57096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f69418a517d57096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f69418a517d57096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f69418a517d57096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f69418a517d57096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f69418a517d57096)]
    fn rust_f69418a517d57096(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f69418a517d57096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f69418a517d57096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F69418A517D57096,
        GROUP_NAME,
        "count_rust_ts_f69418a517d57096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f69418a517d57096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f69418a517d57096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f69418a517d57096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f69418a517d57096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f69418a517d57096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f69418a517d57096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f69418a517d57096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f69418a517d57096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f69418a517d57096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f69418a517d57096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f69418a517d57096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f69418a517d57096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f69418a517d57096)]
    fn reference_f69418a517d57096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f69418a517d57096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f86edf5dcfbcbcf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F86EDF5DCFBCBCF1,
        GROUP_NAME,
        "count_rust_vite_client_f86edf5dcfbcbcf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f86edf5dcfbcbcf1)]
    fn rust_f86edf5dcfbcbcf1(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f86edf5dcfbcbcf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f86edf5dcfbcbcf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F86EDF5DCFBCBCF1,
        GROUP_NAME,
        "count_rust_vite_client_f86edf5dcfbcbcf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f86edf5dcfbcbcf1)]
    fn reference_f86edf5dcfbcbcf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f86edf5dcfbcbcf1"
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
                criterion::BenchmarkId::new(RUST_A6F09018DC932217.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6f09018dc932217(regime);
                    bencher.iter(|| rust_a6f09018dc932217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6F09018DC932217.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6f09018dc932217(regime);
                    bencher.iter(|| reference_a6f09018dc932217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAFB0DB6C79A7D51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aafb0db6c79a7d51(regime);
                    bencher.iter(|| rust_aafb0db6c79a7d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAFB0DB6C79A7D51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aafb0db6c79a7d51(regime);
                    bencher.iter(|| reference_aafb0db6c79a7d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB399D8EB1E2CC42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab399d8eb1e2cc42(regime);
                    bencher.iter(|| rust_ab399d8eb1e2cc42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB399D8EB1E2CC42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab399d8eb1e2cc42(regime);
                    bencher.iter(|| reference_ab399d8eb1e2cc42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B137741A0870EB56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b137741a0870eb56(regime);
                    bencher.iter(|| rust_b137741a0870eb56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B137741A0870EB56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b137741a0870eb56(regime);
                    bencher.iter(|| reference_b137741a0870eb56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B13E801A08771E68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b13e801a08771e68(regime);
                    bencher.iter(|| rust_b13e801a08771e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B13E801A08771E68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b13e801a08771e68(regime);
                    bencher.iter(|| reference_b13e801a08771e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B141E61A087A0191.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b141e61a087a0191(regime);
                    bencher.iter(|| rust_b141e61a087a0191(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B141E61A087A0191.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b141e61a087a0191(regime);
                    bencher.iter(|| reference_b141e61a087a0191(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17B741A08AAB822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17b741a08aab822(regime);
                    bencher.iter(|| rust_b17b741a08aab822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17B741A08AAB822.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17b741a08aab822(regime);
                    bencher.iter(|| reference_b17b741a08aab822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B17ED21A08AD8DB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b17ed21a08ad8db3(regime);
                    bencher.iter(|| rust_b17ed21a08ad8db3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B17ED21A08AD8DB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b17ed21a08ad8db3(regime);
                    bencher.iter(|| reference_b17ed21a08ad8db3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B21B661A0932CBD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b21b661a0932cbd1(regime);
                    bencher.iter(|| rust_b21b661a0932cbd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B21B661A0932CBD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b21b661a0932cbd1(regime);
                    bencher.iter(|| reference_b21b661a0932cbd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B30DCBADFF01BFE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b30dcbadff01bfe4(regime);
                    bencher.iter(|| rust_b30dcbadff01bfe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B30DCBADFF01BFE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b30dcbadff01bfe4(regime);
                    bencher.iter(|| reference_b30dcbadff01bfe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B77E8FA2AAB082A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b77e8fa2aab082a4(regime);
                    bencher.iter(|| rust_b77e8fa2aab082a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B77E8FA2AAB082A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b77e8fa2aab082a4(regime);
                    bencher.iter(|| reference_b77e8fa2aab082a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C276BF255AFA84C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c276bf255afa84c9(regime);
                    bencher.iter(|| rust_c276bf255afa84c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C276BF255AFA84C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c276bf255afa84c9(regime);
                    bencher.iter(|| reference_c276bf255afa84c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D86FA0EA964A9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d86fa0ea964a9f(regime);
                    bencher.iter(|| rust_c6d86fa0ea964a9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D86FA0EA964A9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d86fa0ea964a9f(regime);
                    bencher.iter(|| reference_c6d86fa0ea964a9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE426ED05D00AD83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce426ed05d00ad83(regime);
                    bencher.iter(|| rust_ce426ed05d00ad83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE426ED05D00AD83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce426ed05d00ad83(regime);
                    bencher.iter(|| reference_ce426ed05d00ad83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF656EF8C553FCE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf656ef8c553fce1(regime);
                    bencher.iter(|| rust_cf656ef8c553fce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF656EF8C553FCE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf656ef8c553fce1(regime);
                    bencher.iter(|| reference_cf656ef8c553fce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D00504AFA47113F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d00504afa47113f0(regime);
                    bencher.iter(|| rust_d00504afa47113f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D00504AFA47113F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d00504afa47113f0(regime);
                    bencher.iter(|| reference_d00504afa47113f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D013373F54CBA094.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d013373f54cba094(regime);
                    bencher.iter(|| rust_d013373f54cba094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D013373F54CBA094.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d013373f54cba094(regime);
                    bencher.iter(|| reference_d013373f54cba094(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D30B9E84FABCF8ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d30b9e84fabcf8ed(regime);
                    bencher.iter(|| rust_d30b9e84fabcf8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D30B9E84FABCF8ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d30b9e84fabcf8ed(regime);
                    bencher.iter(|| reference_d30b9e84fabcf8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D35D070E17CD6134.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d35d070e17cd6134(regime);
                    bencher.iter(|| rust_d35d070e17cd6134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D35D070E17CD6134.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d35d070e17cd6134(regime);
                    bencher.iter(|| reference_d35d070e17cd6134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D65466B6E02AB363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d65466b6e02ab363(regime);
                    bencher.iter(|| rust_d65466b6e02ab363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D65466B6E02AB363.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d65466b6e02ab363(regime);
                    bencher.iter(|| reference_d65466b6e02ab363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6D12CB13DC9722F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6d12cb13dc9722f(regime);
                    bencher.iter(|| rust_d6d12cb13dc9722f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6D12CB13DC9722F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6d12cb13dc9722f(regime);
                    bencher.iter(|| reference_d6d12cb13dc9722f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB17F8F7B1024044.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db17f8f7b1024044(regime);
                    bencher.iter(|| rust_db17f8f7b1024044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB17F8F7B1024044.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db17f8f7b1024044(regime);
                    bencher.iter(|| reference_db17f8f7b1024044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DECCC452882BCEC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_deccc452882bcec6(regime);
                    bencher.iter(|| rust_deccc452882bcec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DECCC452882BCEC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_deccc452882bcec6(regime);
                    bencher.iter(|| reference_deccc452882bcec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1E3D8E1B944FF12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1e3d8e1b944ff12(regime);
                    bencher.iter(|| rust_e1e3d8e1b944ff12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1E3D8E1B944FF12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1e3d8e1b944ff12(regime);
                    bencher.iter(|| reference_e1e3d8e1b944ff12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6A1D456611C208D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6a1d456611c208d(regime);
                    bencher.iter(|| rust_e6a1d456611c208d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6A1D456611C208D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6a1d456611c208d(regime);
                    bencher.iter(|| reference_e6a1d456611c208d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7308217E30BF74F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7308217e30bf74f(regime);
                    bencher.iter(|| rust_e7308217e30bf74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7308217E30BF74F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7308217e30bf74f(regime);
                    bencher.iter(|| reference_e7308217e30bf74f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED92F0FFCCCF4C34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed92f0ffcccf4c34(regime);
                    bencher.iter(|| rust_ed92f0ffcccf4c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED92F0FFCCCF4C34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed92f0ffcccf4c34(regime);
                    bencher.iter(|| reference_ed92f0ffcccf4c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF76D64E910F87F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef76d64e910f87f8(regime);
                    bencher.iter(|| rust_ef76d64e910f87f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF76D64E910F87F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef76d64e910f87f8(regime);
                    bencher.iter(|| reference_ef76d64e910f87f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4C1BA3C56CBE43C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4c1ba3c56cbe43c(regime);
                    bencher.iter(|| rust_f4c1ba3c56cbe43c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4C1BA3C56CBE43C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4c1ba3c56cbe43c(regime);
                    bencher.iter(|| reference_f4c1ba3c56cbe43c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F638ACFE08F8875D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f638acfe08f8875d(regime);
                    bencher.iter(|| rust_f638acfe08f8875d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F638ACFE08F8875D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f638acfe08f8875d(regime);
                    bencher.iter(|| reference_f638acfe08f8875d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F69418A517D57096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f69418a517d57096(regime);
                    bencher.iter(|| rust_f69418a517d57096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F69418A517D57096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f69418a517d57096(regime);
                    bencher.iter(|| reference_f69418a517d57096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F86EDF5DCFBCBCF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f86edf5dcfbcbcf1(regime);
                    bencher.iter(|| rust_f86edf5dcfbcbcf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F86EDF5DCFBCBCF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f86edf5dcfbcbcf1(regime);
                    bencher.iter(|| reference_f86edf5dcfbcbcf1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A6F09018DC932217 , REFERENCE_A6F09018DC932217 , RUST_AAFB0DB6C79A7D51 , REFERENCE_AAFB0DB6C79A7D51 , RUST_AB399D8EB1E2CC42 , REFERENCE_AB399D8EB1E2CC42 , RUST_B137741A0870EB56 , REFERENCE_B137741A0870EB56 , RUST_B13E801A08771E68 , REFERENCE_B13E801A08771E68 , RUST_B141E61A087A0191 , REFERENCE_B141E61A087A0191 , RUST_B17B741A08AAB822 , REFERENCE_B17B741A08AAB822 , RUST_B17ED21A08AD8DB3 , REFERENCE_B17ED21A08AD8DB3 , RUST_B21B661A0932CBD1 , REFERENCE_B21B661A0932CBD1 , RUST_B30DCBADFF01BFE4 , REFERENCE_B30DCBADFF01BFE4 , RUST_B77E8FA2AAB082A4 , REFERENCE_B77E8FA2AAB082A4 , RUST_C276BF255AFA84C9 , REFERENCE_C276BF255AFA84C9 , RUST_C6D86FA0EA964A9F , REFERENCE_C6D86FA0EA964A9F , RUST_CE426ED05D00AD83 , REFERENCE_CE426ED05D00AD83 , RUST_CF656EF8C553FCE1 , REFERENCE_CF656EF8C553FCE1 , RUST_D00504AFA47113F0 , REFERENCE_D00504AFA47113F0 , RUST_D013373F54CBA094 , REFERENCE_D013373F54CBA094 , RUST_D30B9E84FABCF8ED , REFERENCE_D30B9E84FABCF8ED , RUST_D35D070E17CD6134 , REFERENCE_D35D070E17CD6134 , RUST_D65466B6E02AB363 , REFERENCE_D65466B6E02AB363 , RUST_D6D12CB13DC9722F , REFERENCE_D6D12CB13DC9722F , RUST_DB17F8F7B1024044 , REFERENCE_DB17F8F7B1024044 , RUST_DECCC452882BCEC6 , REFERENCE_DECCC452882BCEC6 , RUST_E1E3D8E1B944FF12 , REFERENCE_E1E3D8E1B944FF12 , RUST_E6A1D456611C208D , REFERENCE_E6A1D456611C208D , RUST_E7308217E30BF74F , REFERENCE_E7308217E30BF74F , RUST_ED92F0FFCCCF4C34 , REFERENCE_ED92F0FFCCCF4C34 , RUST_EF76D64E910F87F8 , REFERENCE_EF76D64E910F87F8 , RUST_F4C1BA3C56CBE43C , REFERENCE_F4C1BA3C56CBE43C , RUST_F638ACFE08F8875D , REFERENCE_F638ACFE08F8875D , RUST_F69418A517D57096 , REFERENCE_F69418A517D57096 , RUST_F86EDF5DCFBCBCF1 , REFERENCE_F86EDF5DCFBCBCF1] , } , } ,);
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
