//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_005";
regexity::regex!(Native0, "sethasnot\\($", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "sethasnot\\($", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "runtime$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "runtime$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "sethas\\($", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "sethas\\($", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\.cjs$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\.cjs$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.js$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.js$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\.iml$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\.iml$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "Helper$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "Helper$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\.styl$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\.styl$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.cts$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.cts$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "tailwindcss-oxide\\.wasi\\.cjs$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "tailwindcss-oxide\\.wasi\\.cjs$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "Array$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Array$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Data$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Data$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "Material$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "Material$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "Notification$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Notification$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.tga$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.tga$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Light$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Light$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\.json$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\.json$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\.astro$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\.astro$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.mdx$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.mdx$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\.css$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\.css$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Camera$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Camera$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.prod\\.js$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.prod\\.js$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "Node$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Node$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\.vue$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\.vue$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "Request$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "Request$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "Once$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "Once$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\*\\/$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\*\\/$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\.patch$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\.patch$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\.delete$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\.delete$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\n```$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\n```$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "Uri$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "Uri$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\/index$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\/index$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13735usize,
        id: "271ed20886eec9fa",
        pattern: "sethasnot\\($",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13713usize,
        id: "273c3bc0a6260a3d",
        pattern: "runtime$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/rollup.config.js",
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
        index: 13734usize,
        id: "327d02b0b7510103",
        pattern: "sethas\\($",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6713usize,
        id: "362afb0a4fae2ded",
        pattern: "\\.cjs$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 6736usize,
        id: "37896ea4ab7e08e0",
        pattern: "\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/internal-rules/index.js",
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
        index: 6733usize,
        id: "3dbae1d5e7013f35",
        pattern: "\\.iml$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/shared.ts",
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
        index: 4892usize,
        id: "3fd2e45cc4ccb9ab",
        pattern: "Helper$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 6772usize,
        id: "46fbc11efd2bb9a3",
        pattern: "\\.styl$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/transformers/stylus/src/StylusTransformer.js",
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
        index: 6721usize,
        id: "47f8490a59e61d07",
        pattern: "\\.cts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 13798usize,
        id: "4b9968804b0a58f2",
        pattern: "tailwindcss-oxide\\.wasi\\.cjs$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-standalone/scripts/build.ts",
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
        index: 4639usize,
        id: "4f26d3dc02b18546",
        pattern: "Array$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 4800usize,
        id: "505aa6b92ca99af3",
        pattern: "Data$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 4966usize,
        id: "5096eeb5f8834e6c",
        pattern: "Material$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 5028usize,
        id: "5be3f3d61cd964a6",
        pattern: "Notification$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 6775usize,
        id: "6b35948744dc9f17",
        pattern: "\\.tga$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Loader.js",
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
        index: 4935usize,
        id: "79625acab9e5c271",
        pattern: "Light$",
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
        index: 6738usize,
        id: "7afb4c6dba91deab",
        pattern: "\\.json$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 6710usize,
        id: "7dec2e24392a1f76",
        pattern: "\\.astro$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro/index.ts",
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
        index: 6748usize,
        id: "7fc6deb6af29aada",
        pattern: "\\.mdx$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/vite-plugin-mdx-postprocess.ts",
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
        index: 6715usize,
        id: "856d5a0a7cf117a2",
        pattern: "\\.css$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_injected.js",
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
        index: 4754usize,
        id: "88359a89a286c9fe",
        pattern: "Camera$",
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
        index: 6764usize,
        id: "887d2ec088717909",
        pattern: "\\.prod\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/rollup.config.js",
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
        index: 5023usize,
        id: "8a0e8ed87938612b",
        pattern: "Node$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 6782usize,
        id: "8e89a6763f73f2bb",
        pattern: "\\.vue$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/vue/src/index.ts",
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
        index: 5119usize,
        id: "8f838acb52f5e6c2",
        pattern: "Request$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 5037usize,
        id: "936e83f7fae6f480",
        pattern: "Once$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-core/src/componentEmits.ts",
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
        index: 6568usize,
        id: "95421080fabcd126",
        pattern: "\\*\\/$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 6759usize,
        id: "9545f55f29044195",
        pattern: "\\.patch$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/patch.js",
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
        index: 6724usize,
        id: "99324dc68e8bff98",
        pattern: "\\.delete$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 8100usize,
        id: "9aa17594e782a333",
        pattern: "\\n```$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 5221usize,
        id: "9cd3b4effd9a569b",
        pattern: "Uri$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 6885usize,
        id: "a344339a42c674b4",
        pattern: "\\/index$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/utils.ts",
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
    fn setup_rust_271ed20886eec9fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_271ED20886EEC9FA,
        GROUP_NAME,
        "count_rust_sethasnot_271ed20886eec9fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_271ed20886eec9fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_271ed20886eec9fa)]
    fn rust_271ed20886eec9fa(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_271ed20886eec9fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_271ed20886eec9fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_271ED20886EEC9FA,
        GROUP_NAME,
        "count_rust_sethasnot_271ed20886eec9fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_271ed20886eec9fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_271ed20886eec9fa)]
    fn reference_271ed20886eec9fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_271ed20886eec9fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_273c3bc0a6260a3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_273C3BC0A6260A3D,
        GROUP_NAME,
        "count_rust_runtime_273c3bc0a6260a3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_273c3bc0a6260a3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_273c3bc0a6260a3d)]
    fn rust_273c3bc0a6260a3d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_273c3bc0a6260a3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_273c3bc0a6260a3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_273C3BC0A6260A3D,
        GROUP_NAME,
        "count_rust_runtime_273c3bc0a6260a3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_273c3bc0a6260a3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_273c3bc0a6260a3d)]
    fn reference_273c3bc0a6260a3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_273c3bc0a6260a3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_327d02b0b7510103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_327D02B0B7510103,
        GROUP_NAME,
        "count_rust_sethas_327d02b0b7510103"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::space_run(args = (8usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::alternating(args = (10usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_327d02b0b7510103)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_327d02b0b7510103)]
    fn rust_327d02b0b7510103(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_327d02b0b7510103"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_327d02b0b7510103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_327D02B0B7510103,
        GROUP_NAME,
        "count_rust_sethas_327d02b0b7510103"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_327d02b0b7510103)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_327d02b0b7510103)]
    fn reference_327d02b0b7510103(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_327d02b0b7510103"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_362afb0a4fae2ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_362AFB0A4FAE2DED, GROUP_NAME, "count_rust_cjs_362afb0a4fae2ded")]
    #[bench::empty(args = (0usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::space_run(args = (8usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::alternating(args = (10usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_362afb0a4fae2ded)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_362afb0a4fae2ded)]
    fn rust_362afb0a4fae2ded(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_362afb0a4fae2ded"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_362afb0a4fae2ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_362AFB0A4FAE2DED,
        GROUP_NAME,
        "count_rust_cjs_362afb0a4fae2ded"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_362afb0a4fae2ded)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_362afb0a4fae2ded)]
    fn reference_362afb0a4fae2ded(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_362afb0a4fae2ded"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37896ea4ab7e08e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_37896EA4AB7E08E0, GROUP_NAME, "count_rust_js_37896ea4ab7e08e0")]
    #[bench::empty(args = (0usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37896ea4ab7e08e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37896ea4ab7e08e0)]
    fn rust_37896ea4ab7e08e0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37896ea4ab7e08e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37896ea4ab7e08e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37896EA4AB7E08E0,
        GROUP_NAME,
        "count_rust_js_37896ea4ab7e08e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37896ea4ab7e08e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37896ea4ab7e08e0)]
    fn reference_37896ea4ab7e08e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37896ea4ab7e08e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dbae1d5e7013f35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3DBAE1D5E7013F35, GROUP_NAME, "count_rust_iml_3dbae1d5e7013f35")]
    #[bench::empty(args = (0usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dbae1d5e7013f35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dbae1d5e7013f35)]
    fn rust_3dbae1d5e7013f35(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dbae1d5e7013f35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dbae1d5e7013f35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DBAE1D5E7013F35,
        GROUP_NAME,
        "count_rust_iml_3dbae1d5e7013f35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dbae1d5e7013f35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dbae1d5e7013f35)]
    fn reference_3dbae1d5e7013f35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dbae1d5e7013f35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fd2e45cc4ccb9ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FD2E45CC4CCB9AB,
        GROUP_NAME,
        "count_rust_helper_3fd2e45cc4ccb9ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fd2e45cc4ccb9ab)]
    fn rust_3fd2e45cc4ccb9ab(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fd2e45cc4ccb9ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fd2e45cc4ccb9ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FD2E45CC4CCB9AB,
        GROUP_NAME,
        "count_rust_helper_3fd2e45cc4ccb9ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fd2e45cc4ccb9ab)]
    fn reference_3fd2e45cc4ccb9ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fd2e45cc4ccb9ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46fbc11efd2bb9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_46FBC11EFD2BB9A3, GROUP_NAME, "count_rust_styl_46fbc11efd2bb9a3")]
    #[bench::empty(args = (0usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46fbc11efd2bb9a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46fbc11efd2bb9a3)]
    fn rust_46fbc11efd2bb9a3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46fbc11efd2bb9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46fbc11efd2bb9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46FBC11EFD2BB9A3,
        GROUP_NAME,
        "count_rust_styl_46fbc11efd2bb9a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46fbc11efd2bb9a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46fbc11efd2bb9a3)]
    fn reference_46fbc11efd2bb9a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46fbc11efd2bb9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47f8490a59e61d07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47F8490A59E61D07, GROUP_NAME, "count_rust_cts_47f8490a59e61d07")]
    #[bench::empty(args = (0usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47f8490a59e61d07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47f8490a59e61d07)]
    fn rust_47f8490a59e61d07(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47f8490a59e61d07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47f8490a59e61d07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47F8490A59E61D07,
        GROUP_NAME,
        "count_rust_cts_47f8490a59e61d07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47f8490a59e61d07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47f8490a59e61d07)]
    fn reference_47f8490a59e61d07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47f8490a59e61d07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b9968804b0a58f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B9968804B0A58F2,
        GROUP_NAME,
        "count_rust_tailwindcss_oxide_wasi_cjs_4b9968804b0a58f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b9968804b0a58f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b9968804b0a58f2)]
    fn rust_4b9968804b0a58f2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b9968804b0a58f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b9968804b0a58f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B9968804B0A58F2,
        GROUP_NAME,
        "count_rust_tailwindcss_oxide_wasi_cjs_4b9968804b0a58f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b9968804b0a58f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b9968804b0a58f2)]
    fn reference_4b9968804b0a58f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b9968804b0a58f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f26d3dc02b18546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4F26D3DC02B18546, GROUP_NAME, "count_rust_array_4f26d3dc02b18546")]
    #[bench::empty(args = (0usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f26d3dc02b18546)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f26d3dc02b18546)]
    fn rust_4f26d3dc02b18546(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f26d3dc02b18546"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f26d3dc02b18546(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F26D3DC02B18546,
        GROUP_NAME,
        "count_rust_array_4f26d3dc02b18546"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f26d3dc02b18546)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f26d3dc02b18546)]
    fn reference_4f26d3dc02b18546(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f26d3dc02b18546"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_505aa6b92ca99af3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_505AA6B92CA99AF3, GROUP_NAME, "count_rust_data_505aa6b92ca99af3")]
    #[bench::empty(args = (0usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_505aa6b92ca99af3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_505aa6b92ca99af3)]
    fn rust_505aa6b92ca99af3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_505aa6b92ca99af3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_505aa6b92ca99af3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_505AA6B92CA99AF3,
        GROUP_NAME,
        "count_rust_data_505aa6b92ca99af3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_505aa6b92ca99af3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_505aa6b92ca99af3)]
    fn reference_505aa6b92ca99af3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_505aa6b92ca99af3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5096eeb5f8834e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5096EEB5F8834E6C,
        GROUP_NAME,
        "count_rust_material_5096eeb5f8834e6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5096eeb5f8834e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5096eeb5f8834e6c)]
    fn rust_5096eeb5f8834e6c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5096eeb5f8834e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5096eeb5f8834e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5096EEB5F8834E6C,
        GROUP_NAME,
        "count_rust_material_5096eeb5f8834e6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5096eeb5f8834e6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5096eeb5f8834e6c)]
    fn reference_5096eeb5f8834e6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5096eeb5f8834e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5be3f3d61cd964a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BE3F3D61CD964A6,
        GROUP_NAME,
        "count_rust_notification_5be3f3d61cd964a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5be3f3d61cd964a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5be3f3d61cd964a6)]
    fn rust_5be3f3d61cd964a6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5be3f3d61cd964a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5be3f3d61cd964a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BE3F3D61CD964A6,
        GROUP_NAME,
        "count_rust_notification_5be3f3d61cd964a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5be3f3d61cd964a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5be3f3d61cd964a6)]
    fn reference_5be3f3d61cd964a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5be3f3d61cd964a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b35948744dc9f17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6B35948744DC9F17, GROUP_NAME, "count_rust_tga_6b35948744dc9f17")]
    #[bench::empty(args = (0usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b35948744dc9f17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b35948744dc9f17)]
    fn rust_6b35948744dc9f17(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b35948744dc9f17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b35948744dc9f17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B35948744DC9F17,
        GROUP_NAME,
        "count_rust_tga_6b35948744dc9f17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b35948744dc9f17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b35948744dc9f17)]
    fn reference_6b35948744dc9f17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b35948744dc9f17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79625acab9e5c271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79625ACAB9E5C271, GROUP_NAME, "count_rust_light_79625acab9e5c271")]
    #[bench::empty(args = (0usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79625acab9e5c271)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79625acab9e5c271)]
    fn rust_79625acab9e5c271(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79625acab9e5c271"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79625acab9e5c271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79625ACAB9E5C271,
        GROUP_NAME,
        "count_rust_light_79625acab9e5c271"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79625acab9e5c271)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79625acab9e5c271)]
    fn reference_79625acab9e5c271(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79625acab9e5c271"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7afb4c6dba91deab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7AFB4C6DBA91DEAB, GROUP_NAME, "count_rust_json_7afb4c6dba91deab")]
    #[bench::empty(args = (0usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7afb4c6dba91deab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7afb4c6dba91deab)]
    fn rust_7afb4c6dba91deab(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7afb4c6dba91deab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7afb4c6dba91deab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AFB4C6DBA91DEAB,
        GROUP_NAME,
        "count_rust_json_7afb4c6dba91deab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7afb4c6dba91deab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7afb4c6dba91deab)]
    fn reference_7afb4c6dba91deab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7afb4c6dba91deab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dec2e24392a1f76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7DEC2E24392A1F76, GROUP_NAME, "count_rust_astro_7dec2e24392a1f76")]
    #[bench::empty(args = (0usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dec2e24392a1f76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dec2e24392a1f76)]
    fn rust_7dec2e24392a1f76(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dec2e24392a1f76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dec2e24392a1f76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DEC2E24392A1F76,
        GROUP_NAME,
        "count_rust_astro_7dec2e24392a1f76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dec2e24392a1f76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dec2e24392a1f76)]
    fn reference_7dec2e24392a1f76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dec2e24392a1f76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fc6deb6af29aada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FC6DEB6AF29AADA, GROUP_NAME, "count_rust_mdx_7fc6deb6af29aada")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fc6deb6af29aada)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fc6deb6af29aada)]
    fn rust_7fc6deb6af29aada(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fc6deb6af29aada"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fc6deb6af29aada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FC6DEB6AF29AADA,
        GROUP_NAME,
        "count_rust_mdx_7fc6deb6af29aada"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fc6deb6af29aada)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fc6deb6af29aada)]
    fn reference_7fc6deb6af29aada(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fc6deb6af29aada"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_856d5a0a7cf117a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_856D5A0A7CF117A2, GROUP_NAME, "count_rust_css_856d5a0a7cf117a2")]
    #[bench::empty(args = (0usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_856d5a0a7cf117a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_856d5a0a7cf117a2)]
    fn rust_856d5a0a7cf117a2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_856d5a0a7cf117a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_856d5a0a7cf117a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_856D5A0A7CF117A2,
        GROUP_NAME,
        "count_rust_css_856d5a0a7cf117a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_856d5a0a7cf117a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_856d5a0a7cf117a2)]
    fn reference_856d5a0a7cf117a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_856d5a0a7cf117a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88359a89a286c9fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88359A89A286C9FE,
        GROUP_NAME,
        "count_rust_camera_88359a89a286c9fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88359a89a286c9fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88359a89a286c9fe)]
    fn rust_88359a89a286c9fe(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88359a89a286c9fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88359a89a286c9fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88359A89A286C9FE,
        GROUP_NAME,
        "count_rust_camera_88359a89a286c9fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88359a89a286c9fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88359a89a286c9fe)]
    fn reference_88359a89a286c9fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88359a89a286c9fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_887d2ec088717909(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_887D2EC088717909,
        GROUP_NAME,
        "count_rust_prod_js_887d2ec088717909"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_887d2ec088717909)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_887d2ec088717909)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_887d2ec088717909)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_887d2ec088717909)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_887d2ec088717909)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_887d2ec088717909)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_887d2ec088717909)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_887d2ec088717909)]
    #[bench::space_run(args = (8usize), setup = setup_rust_887d2ec088717909)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_887d2ec088717909)]
    #[bench::alternating(args = (10usize), setup = setup_rust_887d2ec088717909)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_887d2ec088717909)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_887d2ec088717909)]
    fn rust_887d2ec088717909(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_887d2ec088717909"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_887d2ec088717909(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_887D2EC088717909,
        GROUP_NAME,
        "count_rust_prod_js_887d2ec088717909"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_887d2ec088717909)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_887d2ec088717909)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_887d2ec088717909)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_887d2ec088717909)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_887d2ec088717909)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_887d2ec088717909)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_887d2ec088717909)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_887d2ec088717909)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_887d2ec088717909)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_887d2ec088717909)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_887d2ec088717909)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_887d2ec088717909)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_887d2ec088717909)]
    fn reference_887d2ec088717909(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_887d2ec088717909"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a0e8ed87938612b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8A0E8ED87938612B, GROUP_NAME, "count_rust_node_8a0e8ed87938612b")]
    #[bench::empty(args = (0usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a0e8ed87938612b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a0e8ed87938612b)]
    fn rust_8a0e8ed87938612b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a0e8ed87938612b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a0e8ed87938612b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A0E8ED87938612B,
        GROUP_NAME,
        "count_rust_node_8a0e8ed87938612b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a0e8ed87938612b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a0e8ed87938612b)]
    fn reference_8a0e8ed87938612b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a0e8ed87938612b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e89a6763f73f2bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E89A6763F73F2BB, GROUP_NAME, "count_rust_vue_8e89a6763f73f2bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e89a6763f73f2bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e89a6763f73f2bb)]
    fn rust_8e89a6763f73f2bb(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e89a6763f73f2bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e89a6763f73f2bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E89A6763F73F2BB,
        GROUP_NAME,
        "count_rust_vue_8e89a6763f73f2bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e89a6763f73f2bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e89a6763f73f2bb)]
    fn reference_8e89a6763f73f2bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e89a6763f73f2bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f838acb52f5e6c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F838ACB52F5E6C2,
        GROUP_NAME,
        "count_rust_request_8f838acb52f5e6c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f838acb52f5e6c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f838acb52f5e6c2)]
    fn rust_8f838acb52f5e6c2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f838acb52f5e6c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f838acb52f5e6c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F838ACB52F5E6C2,
        GROUP_NAME,
        "count_rust_request_8f838acb52f5e6c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f838acb52f5e6c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f838acb52f5e6c2)]
    fn reference_8f838acb52f5e6c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f838acb52f5e6c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_936e83f7fae6f480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_936E83F7FAE6F480, GROUP_NAME, "count_rust_once_936e83f7fae6f480")]
    #[bench::empty(args = (0usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::space_run(args = (8usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::alternating(args = (10usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_936e83f7fae6f480)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_936e83f7fae6f480)]
    fn rust_936e83f7fae6f480(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_936e83f7fae6f480"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_936e83f7fae6f480(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_936E83F7FAE6F480,
        GROUP_NAME,
        "count_rust_once_936e83f7fae6f480"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_936e83f7fae6f480)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_936e83f7fae6f480)]
    fn reference_936e83f7fae6f480(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_936e83f7fae6f480"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95421080fabcd126(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95421080FABCD126,
        GROUP_NAME,
        "count_rust_pattern_95421080fabcd126"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95421080fabcd126)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95421080fabcd126)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95421080fabcd126)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95421080fabcd126)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95421080fabcd126)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95421080fabcd126)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95421080fabcd126)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95421080fabcd126)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95421080fabcd126)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95421080fabcd126)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95421080fabcd126)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95421080fabcd126)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95421080fabcd126)]
    fn rust_95421080fabcd126(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95421080fabcd126"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95421080fabcd126(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95421080FABCD126,
        GROUP_NAME,
        "count_rust_pattern_95421080fabcd126"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95421080fabcd126)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95421080fabcd126)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95421080fabcd126)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95421080fabcd126)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95421080fabcd126)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95421080fabcd126)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95421080fabcd126)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95421080fabcd126)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95421080fabcd126)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95421080fabcd126)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95421080fabcd126)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95421080fabcd126)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95421080fabcd126)]
    fn reference_95421080fabcd126(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95421080fabcd126"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9545f55f29044195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9545F55F29044195, GROUP_NAME, "count_rust_patch_9545f55f29044195")]
    #[bench::empty(args = (0usize), setup = setup_rust_9545f55f29044195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9545f55f29044195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9545f55f29044195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9545f55f29044195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9545f55f29044195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9545f55f29044195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9545f55f29044195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9545f55f29044195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9545f55f29044195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9545f55f29044195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9545f55f29044195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9545f55f29044195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9545f55f29044195)]
    fn rust_9545f55f29044195(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9545f55f29044195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9545f55f29044195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9545F55F29044195,
        GROUP_NAME,
        "count_rust_patch_9545f55f29044195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9545f55f29044195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9545f55f29044195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9545f55f29044195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9545f55f29044195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9545f55f29044195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9545f55f29044195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9545f55f29044195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9545f55f29044195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9545f55f29044195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9545f55f29044195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9545f55f29044195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9545f55f29044195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9545f55f29044195)]
    fn reference_9545f55f29044195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9545f55f29044195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99324dc68e8bff98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99324DC68E8BFF98,
        GROUP_NAME,
        "count_rust_delete_99324dc68e8bff98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99324dc68e8bff98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99324dc68e8bff98)]
    fn rust_99324dc68e8bff98(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99324dc68e8bff98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99324dc68e8bff98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99324DC68E8BFF98,
        GROUP_NAME,
        "count_rust_delete_99324dc68e8bff98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99324dc68e8bff98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99324dc68e8bff98)]
    fn reference_99324dc68e8bff98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99324dc68e8bff98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9aa17594e782a333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9AA17594E782A333, GROUP_NAME, "count_rust_n_9aa17594e782a333")]
    #[bench::empty(args = (0usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9aa17594e782a333)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9aa17594e782a333)]
    fn rust_9aa17594e782a333(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9aa17594e782a333"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9aa17594e782a333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AA17594E782A333,
        GROUP_NAME,
        "count_rust_n_9aa17594e782a333"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9aa17594e782a333)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9aa17594e782a333)]
    fn reference_9aa17594e782a333(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9aa17594e782a333"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cd3b4effd9a569b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9CD3B4EFFD9A569B, GROUP_NAME, "count_rust_uri_9cd3b4effd9a569b")]
    #[bench::empty(args = (0usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cd3b4effd9a569b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cd3b4effd9a569b)]
    fn rust_9cd3b4effd9a569b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cd3b4effd9a569b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cd3b4effd9a569b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CD3B4EFFD9A569B,
        GROUP_NAME,
        "count_rust_uri_9cd3b4effd9a569b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cd3b4effd9a569b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cd3b4effd9a569b)]
    fn reference_9cd3b4effd9a569b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cd3b4effd9a569b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a344339a42c674b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A344339A42C674B4, GROUP_NAME, "count_rust_index_a344339a42c674b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a344339a42c674b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a344339a42c674b4)]
    fn rust_a344339a42c674b4(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a344339a42c674b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a344339a42c674b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A344339A42C674B4,
        GROUP_NAME,
        "count_rust_index_a344339a42c674b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a344339a42c674b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a344339a42c674b4)]
    fn reference_a344339a42c674b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a344339a42c674b4"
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
                criterion::BenchmarkId::new(RUST_271ED20886EEC9FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_271ed20886eec9fa(regime);
                    bencher.iter(|| rust_271ed20886eec9fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_271ED20886EEC9FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_271ed20886eec9fa(regime);
                    bencher.iter(|| reference_271ed20886eec9fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_273C3BC0A6260A3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_273c3bc0a6260a3d(regime);
                    bencher.iter(|| rust_273c3bc0a6260a3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_273C3BC0A6260A3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_273c3bc0a6260a3d(regime);
                    bencher.iter(|| reference_273c3bc0a6260a3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_327D02B0B7510103.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_327d02b0b7510103(regime);
                    bencher.iter(|| rust_327d02b0b7510103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_327D02B0B7510103.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_327d02b0b7510103(regime);
                    bencher.iter(|| reference_327d02b0b7510103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_362AFB0A4FAE2DED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_362afb0a4fae2ded(regime);
                    bencher.iter(|| rust_362afb0a4fae2ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_362AFB0A4FAE2DED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_362afb0a4fae2ded(regime);
                    bencher.iter(|| reference_362afb0a4fae2ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37896EA4AB7E08E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37896ea4ab7e08e0(regime);
                    bencher.iter(|| rust_37896ea4ab7e08e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37896EA4AB7E08E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37896ea4ab7e08e0(regime);
                    bencher.iter(|| reference_37896ea4ab7e08e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DBAE1D5E7013F35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dbae1d5e7013f35(regime);
                    bencher.iter(|| rust_3dbae1d5e7013f35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DBAE1D5E7013F35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dbae1d5e7013f35(regime);
                    bencher.iter(|| reference_3dbae1d5e7013f35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FD2E45CC4CCB9AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fd2e45cc4ccb9ab(regime);
                    bencher.iter(|| rust_3fd2e45cc4ccb9ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FD2E45CC4CCB9AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fd2e45cc4ccb9ab(regime);
                    bencher.iter(|| reference_3fd2e45cc4ccb9ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46FBC11EFD2BB9A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46fbc11efd2bb9a3(regime);
                    bencher.iter(|| rust_46fbc11efd2bb9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46FBC11EFD2BB9A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46fbc11efd2bb9a3(regime);
                    bencher.iter(|| reference_46fbc11efd2bb9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47F8490A59E61D07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47f8490a59e61d07(regime);
                    bencher.iter(|| rust_47f8490a59e61d07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47F8490A59E61D07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47f8490a59e61d07(regime);
                    bencher.iter(|| reference_47f8490a59e61d07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B9968804B0A58F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b9968804b0a58f2(regime);
                    bencher.iter(|| rust_4b9968804b0a58f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B9968804B0A58F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b9968804b0a58f2(regime);
                    bencher.iter(|| reference_4b9968804b0a58f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F26D3DC02B18546.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f26d3dc02b18546(regime);
                    bencher.iter(|| rust_4f26d3dc02b18546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F26D3DC02B18546.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f26d3dc02b18546(regime);
                    bencher.iter(|| reference_4f26d3dc02b18546(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_505AA6B92CA99AF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_505aa6b92ca99af3(regime);
                    bencher.iter(|| rust_505aa6b92ca99af3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_505AA6B92CA99AF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_505aa6b92ca99af3(regime);
                    bencher.iter(|| reference_505aa6b92ca99af3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5096EEB5F8834E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5096eeb5f8834e6c(regime);
                    bencher.iter(|| rust_5096eeb5f8834e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5096EEB5F8834E6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5096eeb5f8834e6c(regime);
                    bencher.iter(|| reference_5096eeb5f8834e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BE3F3D61CD964A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5be3f3d61cd964a6(regime);
                    bencher.iter(|| rust_5be3f3d61cd964a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BE3F3D61CD964A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5be3f3d61cd964a6(regime);
                    bencher.iter(|| reference_5be3f3d61cd964a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B35948744DC9F17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b35948744dc9f17(regime);
                    bencher.iter(|| rust_6b35948744dc9f17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B35948744DC9F17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b35948744dc9f17(regime);
                    bencher.iter(|| reference_6b35948744dc9f17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79625ACAB9E5C271.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79625acab9e5c271(regime);
                    bencher.iter(|| rust_79625acab9e5c271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79625ACAB9E5C271.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79625acab9e5c271(regime);
                    bencher.iter(|| reference_79625acab9e5c271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AFB4C6DBA91DEAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7afb4c6dba91deab(regime);
                    bencher.iter(|| rust_7afb4c6dba91deab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AFB4C6DBA91DEAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7afb4c6dba91deab(regime);
                    bencher.iter(|| reference_7afb4c6dba91deab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DEC2E24392A1F76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dec2e24392a1f76(regime);
                    bencher.iter(|| rust_7dec2e24392a1f76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DEC2E24392A1F76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dec2e24392a1f76(regime);
                    bencher.iter(|| reference_7dec2e24392a1f76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FC6DEB6AF29AADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fc6deb6af29aada(regime);
                    bencher.iter(|| rust_7fc6deb6af29aada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FC6DEB6AF29AADA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fc6deb6af29aada(regime);
                    bencher.iter(|| reference_7fc6deb6af29aada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_856D5A0A7CF117A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_856d5a0a7cf117a2(regime);
                    bencher.iter(|| rust_856d5a0a7cf117a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_856D5A0A7CF117A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_856d5a0a7cf117a2(regime);
                    bencher.iter(|| reference_856d5a0a7cf117a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88359A89A286C9FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88359a89a286c9fe(regime);
                    bencher.iter(|| rust_88359a89a286c9fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88359A89A286C9FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88359a89a286c9fe(regime);
                    bencher.iter(|| reference_88359a89a286c9fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_887D2EC088717909.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_887d2ec088717909(regime);
                    bencher.iter(|| rust_887d2ec088717909(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_887D2EC088717909.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_887d2ec088717909(regime);
                    bencher.iter(|| reference_887d2ec088717909(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A0E8ED87938612B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a0e8ed87938612b(regime);
                    bencher.iter(|| rust_8a0e8ed87938612b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A0E8ED87938612B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a0e8ed87938612b(regime);
                    bencher.iter(|| reference_8a0e8ed87938612b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E89A6763F73F2BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e89a6763f73f2bb(regime);
                    bencher.iter(|| rust_8e89a6763f73f2bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E89A6763F73F2BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e89a6763f73f2bb(regime);
                    bencher.iter(|| reference_8e89a6763f73f2bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F838ACB52F5E6C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f838acb52f5e6c2(regime);
                    bencher.iter(|| rust_8f838acb52f5e6c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F838ACB52F5E6C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f838acb52f5e6c2(regime);
                    bencher.iter(|| reference_8f838acb52f5e6c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_936E83F7FAE6F480.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_936e83f7fae6f480(regime);
                    bencher.iter(|| rust_936e83f7fae6f480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_936E83F7FAE6F480.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_936e83f7fae6f480(regime);
                    bencher.iter(|| reference_936e83f7fae6f480(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95421080FABCD126.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95421080fabcd126(regime);
                    bencher.iter(|| rust_95421080fabcd126(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95421080FABCD126.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95421080fabcd126(regime);
                    bencher.iter(|| reference_95421080fabcd126(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9545F55F29044195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9545f55f29044195(regime);
                    bencher.iter(|| rust_9545f55f29044195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9545F55F29044195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9545f55f29044195(regime);
                    bencher.iter(|| reference_9545f55f29044195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99324DC68E8BFF98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99324dc68e8bff98(regime);
                    bencher.iter(|| rust_99324dc68e8bff98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99324DC68E8BFF98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99324dc68e8bff98(regime);
                    bencher.iter(|| reference_99324dc68e8bff98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AA17594E782A333.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9aa17594e782a333(regime);
                    bencher.iter(|| rust_9aa17594e782a333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AA17594E782A333.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9aa17594e782a333(regime);
                    bencher.iter(|| reference_9aa17594e782a333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CD3B4EFFD9A569B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cd3b4effd9a569b(regime);
                    bencher.iter(|| rust_9cd3b4effd9a569b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CD3B4EFFD9A569B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cd3b4effd9a569b(regime);
                    bencher.iter(|| reference_9cd3b4effd9a569b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A344339A42C674B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a344339a42c674b4(regime);
                    bencher.iter(|| rust_a344339a42c674b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A344339A42C674B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a344339a42c674b4(regime);
                    bencher.iter(|| reference_a344339a42c674b4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_271ED20886EEC9FA , REFERENCE_271ED20886EEC9FA , RUST_273C3BC0A6260A3D , REFERENCE_273C3BC0A6260A3D , RUST_327D02B0B7510103 , REFERENCE_327D02B0B7510103 , RUST_362AFB0A4FAE2DED , REFERENCE_362AFB0A4FAE2DED , RUST_37896EA4AB7E08E0 , REFERENCE_37896EA4AB7E08E0 , RUST_3DBAE1D5E7013F35 , REFERENCE_3DBAE1D5E7013F35 , RUST_3FD2E45CC4CCB9AB , REFERENCE_3FD2E45CC4CCB9AB , RUST_46FBC11EFD2BB9A3 , REFERENCE_46FBC11EFD2BB9A3 , RUST_47F8490A59E61D07 , REFERENCE_47F8490A59E61D07 , RUST_4B9968804B0A58F2 , REFERENCE_4B9968804B0A58F2 , RUST_4F26D3DC02B18546 , REFERENCE_4F26D3DC02B18546 , RUST_505AA6B92CA99AF3 , REFERENCE_505AA6B92CA99AF3 , RUST_5096EEB5F8834E6C , REFERENCE_5096EEB5F8834E6C , RUST_5BE3F3D61CD964A6 , REFERENCE_5BE3F3D61CD964A6 , RUST_6B35948744DC9F17 , REFERENCE_6B35948744DC9F17 , RUST_79625ACAB9E5C271 , REFERENCE_79625ACAB9E5C271 , RUST_7AFB4C6DBA91DEAB , REFERENCE_7AFB4C6DBA91DEAB , RUST_7DEC2E24392A1F76 , REFERENCE_7DEC2E24392A1F76 , RUST_7FC6DEB6AF29AADA , REFERENCE_7FC6DEB6AF29AADA , RUST_856D5A0A7CF117A2 , REFERENCE_856D5A0A7CF117A2 , RUST_88359A89A286C9FE , REFERENCE_88359A89A286C9FE , RUST_887D2EC088717909 , REFERENCE_887D2EC088717909 , RUST_8A0E8ED87938612B , REFERENCE_8A0E8ED87938612B , RUST_8E89A6763F73F2BB , REFERENCE_8E89A6763F73F2BB , RUST_8F838ACB52F5E6C2 , REFERENCE_8F838ACB52F5E6C2 , RUST_936E83F7FAE6F480 , REFERENCE_936E83F7FAE6F480 , RUST_95421080FABCD126 , REFERENCE_95421080FABCD126 , RUST_9545F55F29044195 , REFERENCE_9545F55F29044195 , RUST_99324DC68E8BFF98 , REFERENCE_99324DC68E8BFF98 , RUST_9AA17594E782A333 , REFERENCE_9AA17594E782A333 , RUST_9CD3B4EFFD9A569B , REFERENCE_9CD3B4EFFD9A569B , RUST_A344339A42C674B4 , REFERENCE_A344339A42C674B4] , } , } ,);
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
