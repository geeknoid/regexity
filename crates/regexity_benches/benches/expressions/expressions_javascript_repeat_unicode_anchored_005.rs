//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_005";
regexity::regex!(Native0, "^\\s*\\n", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*\\n", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\s*\\*", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\s*\\*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*\\/", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*\\/", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\s*at", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\s*at", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\W*javascript:", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\W*javascript:", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[\\s*]*@this", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[\\s*]*@this", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\s*data:", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\s*data:", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^.*\\n", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^.*\\n", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[^#]*#", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[^#]*#", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^.*\\/_actions\\/", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^.*\\/_actions\\/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^.*zipfile:", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^.*zipfile:", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^.*Node\\.js$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^.*Node\\.js$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\s*<\\s*([A-Za-z][A-Za-z0-9]*)\\b",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^\\s*<\\s*([A-Za-z][A-Za-z0-9]*)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s*display:\\s*([a-z]+)\\s*$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\s*display:\\s*([a-z]+)\\s*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\s*commit:\\s*([^\\s]+)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\s*commit:\\s*([^\\s]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\s*#private;\\s*$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\s*#private;\\s*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\s*Shortcuts\\s*$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\s*Shortcuts\\s*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^.*\\.[^\\s]*$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^.*\\.[^\\s]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\s*text\\s*=(.*)$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*text\\s*=(.*)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\s*\\n\\s*\\n", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\s*\\n\\s*\\n", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s*\\+\\s*:", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*\\+\\s*:", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*falls?\\s?through", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*falls?\\s?through", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\s*svelte-ignore\\s", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\s*svelte-ignore\\s", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(\\d\\d:){0,2}\\d\\d?$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(\\d\\d:){0,2}\\d\\d?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(-)?start-(.*?)$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(-)?start-(.*?)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(-)?end-(.*?)$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(-)?end-(.*?)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[+-]?\\d+$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[+-]?\\d+$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\(?([^=)]+)\\)?\\s=> \\{", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\(?([^=)]+)\\)?\\s=> \\{", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^v?(\\d+)\\.(\\d+)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^v?(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^@?([^:]+):(.*)$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^@?([^:]+):(.*)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^-?[a-z_][-\\w]*$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^-?[a-z_][-\\w]*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(?:\\.\\.\\.)?[\\w$]+$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(?:\\.\\.\\.)?[\\w$]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12207usize,
        id: "7fbb48e85568cbfc",
        pattern: "^\\s*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/printer-postcss.js",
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
        index: 12185usize,
        id: "7fbb84e8556931f0",
        pattern: "^\\s*\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 12197usize,
        id: "7fbb89e855693a6f",
        pattern: "^\\s*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 12215usize,
        id: "7fcc40e855773197",
        pattern: "^\\s*at",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/error.ts",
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
        index: 11871usize,
        id: "92399b4c88f4d71d",
        pattern: "^\\W*javascript:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 11268usize,
        id: "a07874d89cd8f5f8",
        pattern: "^[\\s*]*@this",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 12223usize,
        id: "a15b407c80ca7378",
        pattern: "^\\s*data:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 10395usize,
        id: "c86e599f3ba6dcff",
        pattern: "^.*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/scriptUtils.ts",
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
        index: 11326usize,
        id: "c873751bcd1e10d3",
        pattern: "^[^#]*#",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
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
        index: 10394usize,
        id: "c9629a146d6eb309",
        pattern: "^.*\\/_actions\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/actions/runtime/server.ts",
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
        index: 10401usize,
        id: "ffe574320dce9758",
        pattern: "^.*zipfile:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 10389usize,
        id: "1c625d08c1b0cab8",
        pattern: "^.*Node\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/StackTrace.js",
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
        index: 12141usize,
        id: "7b9d82a470d7e27c",
        pattern: "^\\s*<\\s*([A-Za-z][A-Za-z0-9]*)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/satteri/charset.ts",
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
        index: 12224usize,
        id: "28b6fa06bfa14a12",
        pattern: "^\\s*display:\\s*([a-z]+)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/utilities/index.js",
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
        index: 12219usize,
        id: "2609d62dce50f333",
        pattern: "^\\s*commit:\\s*([^\\s]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/.changeset/changelog-generator.mjs",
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
        index: 12030usize,
        id: "7daefb92865581a8",
        pattern: "^\\s*#private;\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/profiler/build-ts.js",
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
        index: 12168usize,
        id: "868b62ae9dfb0b1e",
        pattern: "^\\s*Shortcuts\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/logger/vite.ts",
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
        index: 10393usize,
        id: "e0ce53913779c3a8",
        pattern: "^.*\\.[^\\s]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/ng-schematics/tools/copySchemaFiles.mjs",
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
        index: 12248usize,
        id: "f62186b2b07e1e2e",
        pattern: "^\\s*text\\s*=(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/selectorParser.ts",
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
        index: 12208usize,
        id: "7ceacdb8f41cbb03",
        pattern: "^\\s*\\n\\s*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/printer-postcss.js",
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
        index: 12191usize,
        id: "d5f41a88c7387d1e",
        pattern: "^\\s*\\+\\s*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
        index: 12230usize,
        id: "305aeef4ff0e9f9e",
        pattern: "^\\s*falls?\\s?through",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/line-comment-position.js",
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
        index: 12247usize,
        id: "686b77d8747f2f1f",
        pattern: "^\\s*svelte-ignore\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/extract_svelte_ignore.js",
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
        index: 9997usize,
        id: "8065c6fef3c0de21",
        pattern: "^(\\d\\d:){0,2}\\d\\d?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/clock.ts",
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
        index: 8822usize,
        id: "7b7b9c3a5c072fe1",
        pattern: "^(-)?start-(.*?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/canonicalize-candidates.ts",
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
        index: 8821usize,
        id: "ce7769dbfa340682",
        pattern: "^(-)?end-(.*?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/canonicalize-candidates.ts",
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
        index: 10978usize,
        id: "f0bf30f62eb0fbad",
        pattern: "^[+-]?\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 11729usize,
        id: "0f2628ca4182e527",
        pattern: "^\\(?([^=)]+)\\)?\\s=> \\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-runtime-code.js",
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
        index: 12919usize,
        id: "5e09d907fdda6f68",
        pattern: "^v?(\\d+)\\.(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/generate-supported-browsers.ts",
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
        index: 10644usize,
        id: "7bebb4c5b638f80b",
        pattern: "^@?([^:]+):(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmteam/lib/index.js",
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
        index: 10347usize,
        id: "80a41450af1b7e90",
        pattern: "^-?[a-z_][-\\w]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9174usize,
        id: "2271ba49bef3c15c",
        pattern: "^(?:\\.\\.\\.)?[\\w$]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/create-manifest.ts",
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
    fn setup_native_7fbb48e85568cbfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FBB48E85568CBFC,
        GROUP_NAME,
        "count_javascript_s_n_7fbb48e85568cbfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fbb48e85568cbfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fbb48e85568cbfc)]
    fn native_7fbb48e85568cbfc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fbb48e85568cbfc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fbb48e85568cbfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FBB48E85568CBFC, GROUP_NAME, "count_rust_s_n_7fbb48e85568cbfc")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fbb48e85568cbfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fbb48e85568cbfc)]
    fn rust_7fbb48e85568cbfc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fbb48e85568cbfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fbb48e85568cbfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FBB48E85568CBFC,
        GROUP_NAME,
        "count_rust_s_n_7fbb48e85568cbfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fbb48e85568cbfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fbb48e85568cbfc)]
    fn reference_7fbb48e85568cbfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fbb48e85568cbfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fbb84e8556931f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FBB84E8556931F0,
        GROUP_NAME,
        "count_javascript_s_7fbb84e8556931f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fbb84e8556931f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fbb84e8556931f0)]
    fn native_7fbb84e8556931f0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fbb84e8556931f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fbb84e8556931f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FBB84E8556931F0, GROUP_NAME, "count_rust_s_7fbb84e8556931f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fbb84e8556931f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fbb84e8556931f0)]
    fn rust_7fbb84e8556931f0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fbb84e8556931f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fbb84e8556931f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FBB84E8556931F0,
        GROUP_NAME,
        "count_rust_s_7fbb84e8556931f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fbb84e8556931f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fbb84e8556931f0)]
    fn reference_7fbb84e8556931f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fbb84e8556931f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fbb89e855693a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FBB89E855693A6F,
        GROUP_NAME,
        "count_javascript_s_7fbb89e855693a6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fbb89e855693a6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fbb89e855693a6f)]
    fn native_7fbb89e855693a6f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fbb89e855693a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fbb89e855693a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FBB89E855693A6F, GROUP_NAME, "count_rust_s_7fbb89e855693a6f")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fbb89e855693a6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fbb89e855693a6f)]
    fn rust_7fbb89e855693a6f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fbb89e855693a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fbb89e855693a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FBB89E855693A6F,
        GROUP_NAME,
        "count_rust_s_7fbb89e855693a6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fbb89e855693a6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fbb89e855693a6f)]
    fn reference_7fbb89e855693a6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fbb89e855693a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fcc40e855773197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FCC40E855773197,
        GROUP_NAME,
        "count_javascript_s_at_7fcc40e855773197"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fcc40e855773197)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fcc40e855773197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fcc40e855773197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fcc40e855773197)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fcc40e855773197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fcc40e855773197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fcc40e855773197)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fcc40e855773197)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fcc40e855773197)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fcc40e855773197)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fcc40e855773197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fcc40e855773197)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fcc40e855773197)]
    fn native_7fcc40e855773197(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fcc40e855773197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fcc40e855773197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FCC40E855773197, GROUP_NAME, "count_rust_s_at_7fcc40e855773197")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fcc40e855773197)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fcc40e855773197)]
    fn rust_7fcc40e855773197(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fcc40e855773197"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fcc40e855773197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FCC40E855773197,
        GROUP_NAME,
        "count_rust_s_at_7fcc40e855773197"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fcc40e855773197)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fcc40e855773197)]
    fn reference_7fcc40e855773197(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fcc40e855773197"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92399b4c88f4d71d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92399B4C88F4D71D,
        GROUP_NAME,
        "count_javascript_w_javascript_92399b4c88f4d71d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::space_run(args = (8usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::alternating(args = (10usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92399b4c88f4d71d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92399b4c88f4d71d)]
    fn native_92399b4c88f4d71d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92399b4c88f4d71d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92399b4c88f4d71d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92399B4C88F4D71D,
        GROUP_NAME,
        "count_rust_w_javascript_92399b4c88f4d71d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92399b4c88f4d71d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92399b4c88f4d71d)]
    fn rust_92399b4c88f4d71d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92399b4c88f4d71d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92399b4c88f4d71d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92399B4C88F4D71D,
        GROUP_NAME,
        "count_rust_w_javascript_92399b4c88f4d71d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92399b4c88f4d71d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92399b4c88f4d71d)]
    fn reference_92399b4c88f4d71d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92399b4c88f4d71d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a07874d89cd8f5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A07874D89CD8F5F8,
        GROUP_NAME,
        "count_javascript_s_this_a07874d89cd8f5f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a07874d89cd8f5f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a07874d89cd8f5f8)]
    fn native_a07874d89cd8f5f8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a07874d89cd8f5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a07874d89cd8f5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A07874D89CD8F5F8,
        GROUP_NAME,
        "count_rust_s_this_a07874d89cd8f5f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a07874d89cd8f5f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a07874d89cd8f5f8)]
    fn rust_a07874d89cd8f5f8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a07874d89cd8f5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a07874d89cd8f5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A07874D89CD8F5F8,
        GROUP_NAME,
        "count_rust_s_this_a07874d89cd8f5f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a07874d89cd8f5f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a07874d89cd8f5f8)]
    fn reference_a07874d89cd8f5f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a07874d89cd8f5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a15b407c80ca7378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A15B407C80CA7378,
        GROUP_NAME,
        "count_javascript_s_data_a15b407c80ca7378"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::space_run(args = (8usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::alternating(args = (10usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a15b407c80ca7378)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a15b407c80ca7378)]
    fn native_a15b407c80ca7378(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a15b407c80ca7378"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a15b407c80ca7378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A15B407C80CA7378,
        GROUP_NAME,
        "count_rust_s_data_a15b407c80ca7378"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a15b407c80ca7378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a15b407c80ca7378)]
    fn rust_a15b407c80ca7378(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a15b407c80ca7378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a15b407c80ca7378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A15B407C80CA7378,
        GROUP_NAME,
        "count_rust_s_data_a15b407c80ca7378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a15b407c80ca7378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a15b407c80ca7378)]
    fn reference_a15b407c80ca7378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a15b407c80ca7378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c86e599f3ba6dcff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C86E599F3BA6DCFF,
        GROUP_NAME,
        "count_javascript_n_c86e599f3ba6dcff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::space_run(args = (8usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::alternating(args = (10usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c86e599f3ba6dcff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c86e599f3ba6dcff)]
    fn native_c86e599f3ba6dcff(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c86e599f3ba6dcff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c86e599f3ba6dcff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C86E599F3BA6DCFF, GROUP_NAME, "count_rust_n_c86e599f3ba6dcff")]
    #[bench::empty(args = (0usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c86e599f3ba6dcff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c86e599f3ba6dcff)]
    fn rust_c86e599f3ba6dcff(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c86e599f3ba6dcff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c86e599f3ba6dcff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C86E599F3BA6DCFF,
        GROUP_NAME,
        "count_rust_n_c86e599f3ba6dcff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c86e599f3ba6dcff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c86e599f3ba6dcff)]
    fn reference_c86e599f3ba6dcff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c86e599f3ba6dcff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c873751bcd1e10d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C873751BCD1E10D3,
        GROUP_NAME,
        "count_rust_pattern_c873751bcd1e10d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c873751bcd1e10d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c873751bcd1e10d3)]
    fn rust_c873751bcd1e10d3(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c873751bcd1e10d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c873751bcd1e10d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C873751BCD1E10D3,
        GROUP_NAME,
        "count_rust_pattern_c873751bcd1e10d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c873751bcd1e10d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c873751bcd1e10d3)]
    fn reference_c873751bcd1e10d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c873751bcd1e10d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9629a146d6eb309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9629A146D6EB309,
        GROUP_NAME,
        "count_javascript_actions_c9629a146d6eb309"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9629a146d6eb309)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9629a146d6eb309)]
    fn native_c9629a146d6eb309(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9629a146d6eb309"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9629a146d6eb309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9629A146D6EB309,
        GROUP_NAME,
        "count_rust_actions_c9629a146d6eb309"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9629a146d6eb309)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9629a146d6eb309)]
    fn rust_c9629a146d6eb309(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9629a146d6eb309"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9629a146d6eb309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9629A146D6EB309,
        GROUP_NAME,
        "count_rust_actions_c9629a146d6eb309"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9629a146d6eb309)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9629a146d6eb309)]
    fn reference_c9629a146d6eb309(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9629a146d6eb309"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffe574320dce9758(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFE574320DCE9758,
        GROUP_NAME,
        "count_javascript_zipfile_ffe574320dce9758"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffe574320dce9758)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffe574320dce9758)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffe574320dce9758)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffe574320dce9758)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffe574320dce9758)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffe574320dce9758)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffe574320dce9758)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffe574320dce9758)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffe574320dce9758)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffe574320dce9758)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffe574320dce9758)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffe574320dce9758)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffe574320dce9758)]
    fn native_ffe574320dce9758(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffe574320dce9758"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffe574320dce9758(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFE574320DCE9758,
        GROUP_NAME,
        "count_rust_zipfile_ffe574320dce9758"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffe574320dce9758)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffe574320dce9758)]
    fn rust_ffe574320dce9758(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffe574320dce9758"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffe574320dce9758(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFE574320DCE9758,
        GROUP_NAME,
        "count_rust_zipfile_ffe574320dce9758"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffe574320dce9758)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffe574320dce9758)]
    fn reference_ffe574320dce9758(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffe574320dce9758"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c625d08c1b0cab8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C625D08C1B0CAB8,
        GROUP_NAME,
        "count_javascript_node_js_1c625d08c1b0cab8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c625d08c1b0cab8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c625d08c1b0cab8)]
    fn native_1c625d08c1b0cab8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c625d08c1b0cab8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c625d08c1b0cab8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C625D08C1B0CAB8,
        GROUP_NAME,
        "count_rust_node_js_1c625d08c1b0cab8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c625d08c1b0cab8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c625d08c1b0cab8)]
    fn rust_1c625d08c1b0cab8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c625d08c1b0cab8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c625d08c1b0cab8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C625D08C1B0CAB8,
        GROUP_NAME,
        "count_rust_node_js_1c625d08c1b0cab8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c625d08c1b0cab8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c625d08c1b0cab8)]
    fn reference_1c625d08c1b0cab8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c625d08c1b0cab8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b9d82a470d7e27c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B9D82A470D7E27C,
        GROUP_NAME,
        "count_javascript_s_s_a_za_7b9d82a470d7e27c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b9d82a470d7e27c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b9d82a470d7e27c)]
    fn native_7b9d82a470d7e27c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b9d82a470d7e27c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b9d82a470d7e27c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B9D82A470D7E27C,
        GROUP_NAME,
        "count_rust_s_s_a_za_7b9d82a470d7e27c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b9d82a470d7e27c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b9d82a470d7e27c)]
    fn rust_7b9d82a470d7e27c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b9d82a470d7e27c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b9d82a470d7e27c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B9D82A470D7E27C,
        GROUP_NAME,
        "count_rust_s_s_a_za_7b9d82a470d7e27c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b9d82a470d7e27c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b9d82a470d7e27c)]
    fn reference_7b9d82a470d7e27c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b9d82a470d7e27c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28b6fa06bfa14a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28B6FA06BFA14A12,
        GROUP_NAME,
        "count_javascript_s_display_s_a_28b6fa06bfa14a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::space_run(args = (8usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::alternating(args = (10usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28b6fa06bfa14a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28b6fa06bfa14a12)]
    fn native_28b6fa06bfa14a12(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28b6fa06bfa14a12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28b6fa06bfa14a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28B6FA06BFA14A12,
        GROUP_NAME,
        "count_rust_s_display_s_a_28b6fa06bfa14a12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28b6fa06bfa14a12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28b6fa06bfa14a12)]
    fn rust_28b6fa06bfa14a12(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28b6fa06bfa14a12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28b6fa06bfa14a12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28B6FA06BFA14A12,
        GROUP_NAME,
        "count_rust_s_display_s_a_28b6fa06bfa14a12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28b6fa06bfa14a12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28b6fa06bfa14a12)]
    fn reference_28b6fa06bfa14a12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28b6fa06bfa14a12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2609d62dce50f333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2609D62DCE50F333,
        GROUP_NAME,
        "count_javascript_s_commit_s_s_2609d62dce50f333"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2609d62dce50f333)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2609d62dce50f333)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2609d62dce50f333)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2609d62dce50f333)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2609d62dce50f333)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2609d62dce50f333)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2609d62dce50f333)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2609d62dce50f333)]
    #[bench::space_run(args = (8usize), setup = setup_native_2609d62dce50f333)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2609d62dce50f333)]
    #[bench::alternating(args = (10usize), setup = setup_native_2609d62dce50f333)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2609d62dce50f333)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2609d62dce50f333)]
    fn native_2609d62dce50f333(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2609d62dce50f333"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2609d62dce50f333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2609D62DCE50F333,
        GROUP_NAME,
        "count_rust_s_commit_s_s_2609d62dce50f333"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2609d62dce50f333)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2609d62dce50f333)]
    fn rust_2609d62dce50f333(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2609d62dce50f333"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2609d62dce50f333(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2609D62DCE50F333,
        GROUP_NAME,
        "count_rust_s_commit_s_s_2609d62dce50f333"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2609d62dce50f333)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2609d62dce50f333)]
    fn reference_2609d62dce50f333(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2609d62dce50f333"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7daefb92865581a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DAEFB92865581A8,
        GROUP_NAME,
        "count_javascript_s_private_s_7daefb92865581a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7daefb92865581a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7daefb92865581a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7daefb92865581a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7daefb92865581a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7daefb92865581a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7daefb92865581a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7daefb92865581a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7daefb92865581a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7daefb92865581a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7daefb92865581a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7daefb92865581a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7daefb92865581a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7daefb92865581a8)]
    fn native_7daefb92865581a8(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7daefb92865581a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7daefb92865581a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DAEFB92865581A8,
        GROUP_NAME,
        "count_rust_s_private_s_7daefb92865581a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7daefb92865581a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7daefb92865581a8)]
    fn rust_7daefb92865581a8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7daefb92865581a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7daefb92865581a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DAEFB92865581A8,
        GROUP_NAME,
        "count_rust_s_private_s_7daefb92865581a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7daefb92865581a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7daefb92865581a8)]
    fn reference_7daefb92865581a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7daefb92865581a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_868b62ae9dfb0b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_868B62AE9DFB0B1E,
        GROUP_NAME,
        "count_javascript_s_shortcuts_s_868b62ae9dfb0b1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_868b62ae9dfb0b1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_868b62ae9dfb0b1e)]
    fn native_868b62ae9dfb0b1e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_868b62ae9dfb0b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_868b62ae9dfb0b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_868B62AE9DFB0B1E,
        GROUP_NAME,
        "count_rust_s_shortcuts_s_868b62ae9dfb0b1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_868b62ae9dfb0b1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_868b62ae9dfb0b1e)]
    fn rust_868b62ae9dfb0b1e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_868b62ae9dfb0b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_868b62ae9dfb0b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_868B62AE9DFB0B1E,
        GROUP_NAME,
        "count_rust_s_shortcuts_s_868b62ae9dfb0b1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_868b62ae9dfb0b1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_868b62ae9dfb0b1e)]
    fn reference_868b62ae9dfb0b1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_868b62ae9dfb0b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0ce53913779c3a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0CE53913779C3A8,
        GROUP_NAME,
        "count_javascript_s_e0ce53913779c3a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0ce53913779c3a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0ce53913779c3a8)]
    fn native_e0ce53913779c3a8(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0ce53913779c3a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0ce53913779c3a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0CE53913779C3A8, GROUP_NAME, "count_rust_s_e0ce53913779c3a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0ce53913779c3a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0ce53913779c3a8)]
    fn rust_e0ce53913779c3a8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0ce53913779c3a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0ce53913779c3a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0CE53913779C3A8,
        GROUP_NAME,
        "count_rust_s_e0ce53913779c3a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0ce53913779c3a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0ce53913779c3a8)]
    fn reference_e0ce53913779c3a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0ce53913779c3a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f62186b2b07e1e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F62186B2B07E1E2E,
        GROUP_NAME,
        "count_javascript_s_text_s_f62186b2b07e1e2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f62186b2b07e1e2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f62186b2b07e1e2e)]
    fn native_f62186b2b07e1e2e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f62186b2b07e1e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f62186b2b07e1e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F62186B2B07E1E2E,
        GROUP_NAME,
        "count_rust_s_text_s_f62186b2b07e1e2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f62186b2b07e1e2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f62186b2b07e1e2e)]
    fn rust_f62186b2b07e1e2e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f62186b2b07e1e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f62186b2b07e1e2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F62186B2B07E1E2E,
        GROUP_NAME,
        "count_rust_s_text_s_f62186b2b07e1e2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f62186b2b07e1e2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f62186b2b07e1e2e)]
    fn reference_f62186b2b07e1e2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f62186b2b07e1e2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ceacdb8f41cbb03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CEACDB8F41CBB03,
        GROUP_NAME,
        "count_javascript_s_n_s_n_7ceacdb8f41cbb03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ceacdb8f41cbb03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ceacdb8f41cbb03)]
    fn native_7ceacdb8f41cbb03(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ceacdb8f41cbb03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ceacdb8f41cbb03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CEACDB8F41CBB03,
        GROUP_NAME,
        "count_rust_s_n_s_n_7ceacdb8f41cbb03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ceacdb8f41cbb03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ceacdb8f41cbb03)]
    fn rust_7ceacdb8f41cbb03(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ceacdb8f41cbb03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ceacdb8f41cbb03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CEACDB8F41CBB03,
        GROUP_NAME,
        "count_rust_s_n_s_n_7ceacdb8f41cbb03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ceacdb8f41cbb03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ceacdb8f41cbb03)]
    fn reference_7ceacdb8f41cbb03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ceacdb8f41cbb03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5f41a88c7387d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5F41A88C7387D1E,
        GROUP_NAME,
        "count_javascript_s_s_d5f41a88c7387d1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5f41a88c7387d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5f41a88c7387d1e)]
    fn native_d5f41a88c7387d1e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5f41a88c7387d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5f41a88c7387d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D5F41A88C7387D1E, GROUP_NAME, "count_rust_s_s_d5f41a88c7387d1e")]
    #[bench::empty(args = (0usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5f41a88c7387d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5f41a88c7387d1e)]
    fn rust_d5f41a88c7387d1e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5f41a88c7387d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f41a88c7387d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F41A88C7387D1E,
        GROUP_NAME,
        "count_rust_s_s_d5f41a88c7387d1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f41a88c7387d1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f41a88c7387d1e)]
    fn reference_d5f41a88c7387d1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f41a88c7387d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_305aeef4ff0e9f9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_305AEEF4FF0E9F9E,
        GROUP_NAME,
        "count_javascript_s_falls_s_through_305aeef4ff0e9f9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_305aeef4ff0e9f9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_305aeef4ff0e9f9e)]
    fn native_305aeef4ff0e9f9e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_305aeef4ff0e9f9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_305aeef4ff0e9f9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_305AEEF4FF0E9F9E,
        GROUP_NAME,
        "count_rust_s_falls_s_through_305aeef4ff0e9f9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_305aeef4ff0e9f9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_305aeef4ff0e9f9e)]
    fn rust_305aeef4ff0e9f9e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_305aeef4ff0e9f9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_305aeef4ff0e9f9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_305AEEF4FF0E9F9E,
        GROUP_NAME,
        "count_rust_s_falls_s_through_305aeef4ff0e9f9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_305aeef4ff0e9f9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_305aeef4ff0e9f9e)]
    fn reference_305aeef4ff0e9f9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_305aeef4ff0e9f9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_686b77d8747f2f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_686B77D8747F2F1F,
        GROUP_NAME,
        "count_javascript_s_svelte_ignore_s_686b77d8747f2f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_686b77d8747f2f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_686b77d8747f2f1f)]
    fn native_686b77d8747f2f1f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_686b77d8747f2f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_686b77d8747f2f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_686B77D8747F2F1F,
        GROUP_NAME,
        "count_rust_s_svelte_ignore_s_686b77d8747f2f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_686b77d8747f2f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_686b77d8747f2f1f)]
    fn rust_686b77d8747f2f1f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_686b77d8747f2f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_686b77d8747f2f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_686B77D8747F2F1F,
        GROUP_NAME,
        "count_rust_s_svelte_ignore_s_686b77d8747f2f1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_686b77d8747f2f1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_686b77d8747f2f1f)]
    fn reference_686b77d8747f2f1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_686b77d8747f2f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8065c6fef3c0de21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8065C6FEF3C0DE21,
        GROUP_NAME,
        "count_javascript_d_d_0_2_8065c6fef3c0de21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::space_run(args = (8usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::alternating(args = (10usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8065c6fef3c0de21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8065c6fef3c0de21)]
    fn native_8065c6fef3c0de21(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8065c6fef3c0de21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8065c6fef3c0de21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8065C6FEF3C0DE21,
        GROUP_NAME,
        "count_rust_d_d_0_2_8065c6fef3c0de21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8065c6fef3c0de21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8065c6fef3c0de21)]
    fn rust_8065c6fef3c0de21(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8065c6fef3c0de21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8065c6fef3c0de21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8065C6FEF3C0DE21,
        GROUP_NAME,
        "count_rust_d_d_0_2_8065c6fef3c0de21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8065c6fef3c0de21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8065c6fef3c0de21)]
    fn reference_8065c6fef3c0de21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8065c6fef3c0de21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b7b9c3a5c072fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B7B9C3A5C072FE1,
        GROUP_NAME,
        "count_javascript_start_7b7b9c3a5c072fe1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b7b9c3a5c072fe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b7b9c3a5c072fe1)]
    fn native_7b7b9c3a5c072fe1(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b7b9c3a5c072fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b7b9c3a5c072fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B7B9C3A5C072FE1, GROUP_NAME, "count_rust_start_7b7b9c3a5c072fe1")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b7b9c3a5c072fe1)]
    fn rust_7b7b9c3a5c072fe1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b7b9c3a5c072fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b7b9c3a5c072fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B7B9C3A5C072FE1,
        GROUP_NAME,
        "count_rust_start_7b7b9c3a5c072fe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b7b9c3a5c072fe1)]
    fn reference_7b7b9c3a5c072fe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b7b9c3a5c072fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce7769dbfa340682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE7769DBFA340682,
        GROUP_NAME,
        "count_javascript_end_ce7769dbfa340682"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce7769dbfa340682)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce7769dbfa340682)]
    fn native_ce7769dbfa340682(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce7769dbfa340682"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce7769dbfa340682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE7769DBFA340682, GROUP_NAME, "count_rust_end_ce7769dbfa340682")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce7769dbfa340682)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce7769dbfa340682)]
    fn rust_ce7769dbfa340682(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce7769dbfa340682"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce7769dbfa340682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE7769DBFA340682,
        GROUP_NAME,
        "count_rust_end_ce7769dbfa340682"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce7769dbfa340682)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce7769dbfa340682)]
    fn reference_ce7769dbfa340682(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce7769dbfa340682"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0bf30f62eb0fbad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0BF30F62EB0FBAD,
        GROUP_NAME,
        "count_javascript_d_f0bf30f62eb0fbad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0bf30f62eb0fbad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0bf30f62eb0fbad)]
    fn native_f0bf30f62eb0fbad(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0bf30f62eb0fbad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0bf30f62eb0fbad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F0BF30F62EB0FBAD, GROUP_NAME, "count_rust_d_f0bf30f62eb0fbad")]
    #[bench::empty(args = (0usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0bf30f62eb0fbad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0bf30f62eb0fbad)]
    fn rust_f0bf30f62eb0fbad(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0bf30f62eb0fbad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0bf30f62eb0fbad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0BF30F62EB0FBAD,
        GROUP_NAME,
        "count_rust_d_f0bf30f62eb0fbad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0bf30f62eb0fbad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0bf30f62eb0fbad)]
    fn reference_f0bf30f62eb0fbad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0bf30f62eb0fbad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f2628ca4182e527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F2628CA4182E527,
        GROUP_NAME,
        "count_javascript_s_0f2628ca4182e527"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f2628ca4182e527)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f2628ca4182e527)]
    fn native_0f2628ca4182e527(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f2628ca4182e527"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f2628ca4182e527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0F2628CA4182E527, GROUP_NAME, "count_rust_s_0f2628ca4182e527")]
    #[bench::empty(args = (0usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f2628ca4182e527)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f2628ca4182e527)]
    fn rust_0f2628ca4182e527(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f2628ca4182e527"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f2628ca4182e527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F2628CA4182E527,
        GROUP_NAME,
        "count_rust_s_0f2628ca4182e527"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f2628ca4182e527)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f2628ca4182e527)]
    fn reference_0f2628ca4182e527(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f2628ca4182e527"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e09d907fdda6f68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E09D907FDDA6F68,
        GROUP_NAME,
        "count_javascript_v_d_d_5e09d907fdda6f68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e09d907fdda6f68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e09d907fdda6f68)]
    fn native_5e09d907fdda6f68(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e09d907fdda6f68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e09d907fdda6f68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E09D907FDDA6F68, GROUP_NAME, "count_rust_v_d_d_5e09d907fdda6f68")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e09d907fdda6f68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e09d907fdda6f68)]
    fn rust_5e09d907fdda6f68(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e09d907fdda6f68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e09d907fdda6f68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E09D907FDDA6F68,
        GROUP_NAME,
        "count_rust_v_d_d_5e09d907fdda6f68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e09d907fdda6f68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e09d907fdda6f68)]
    fn reference_5e09d907fdda6f68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e09d907fdda6f68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bebb4c5b638f80b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BEBB4C5B638F80B,
        GROUP_NAME,
        "count_javascript_pattern_7bebb4c5b638f80b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bebb4c5b638f80b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bebb4c5b638f80b)]
    fn native_7bebb4c5b638f80b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bebb4c5b638f80b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bebb4c5b638f80b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BEBB4C5B638F80B,
        GROUP_NAME,
        "count_rust_pattern_7bebb4c5b638f80b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bebb4c5b638f80b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bebb4c5b638f80b)]
    fn rust_7bebb4c5b638f80b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bebb4c5b638f80b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bebb4c5b638f80b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BEBB4C5B638F80B,
        GROUP_NAME,
        "count_rust_pattern_7bebb4c5b638f80b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bebb4c5b638f80b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bebb4c5b638f80b)]
    fn reference_7bebb4c5b638f80b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bebb4c5b638f80b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80a41450af1b7e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80A41450AF1B7E90,
        GROUP_NAME,
        "count_javascript_a_z_w_80a41450af1b7e90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::space_run(args = (8usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::alternating(args = (10usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80a41450af1b7e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80a41450af1b7e90)]
    fn native_80a41450af1b7e90(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80a41450af1b7e90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80a41450af1b7e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80A41450AF1B7E90, GROUP_NAME, "count_rust_a_z_w_80a41450af1b7e90")]
    #[bench::empty(args = (0usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80a41450af1b7e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80a41450af1b7e90)]
    fn rust_80a41450af1b7e90(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80a41450af1b7e90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80a41450af1b7e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80A41450AF1B7E90,
        GROUP_NAME,
        "count_rust_a_z_w_80a41450af1b7e90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80a41450af1b7e90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80a41450af1b7e90)]
    fn reference_80a41450af1b7e90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80a41450af1b7e90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2271ba49bef3c15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2271BA49BEF3C15C,
        GROUP_NAME,
        "count_javascript_w_2271ba49bef3c15c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2271ba49bef3c15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2271ba49bef3c15c)]
    fn native_2271ba49bef3c15c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2271ba49bef3c15c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2271ba49bef3c15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2271BA49BEF3C15C, GROUP_NAME, "count_rust_w_2271ba49bef3c15c")]
    #[bench::empty(args = (0usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2271ba49bef3c15c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2271ba49bef3c15c)]
    fn rust_2271ba49bef3c15c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2271ba49bef3c15c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2271ba49bef3c15c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2271BA49BEF3C15C,
        GROUP_NAME,
        "count_rust_w_2271ba49bef3c15c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2271ba49bef3c15c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2271ba49bef3c15c)]
    fn reference_2271ba49bef3c15c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2271ba49bef3c15c"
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
                criterion::BenchmarkId::new(NATIVE_7FBB48E85568CBFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fbb48e85568cbfc(regime);
                    bencher.iter(|| native_7fbb48e85568cbfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FBB48E85568CBFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fbb48e85568cbfc(regime);
                    bencher.iter(|| rust_7fbb48e85568cbfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FBB48E85568CBFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fbb48e85568cbfc(regime);
                    bencher.iter(|| reference_7fbb48e85568cbfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FBB84E8556931F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fbb84e8556931f0(regime);
                    bencher.iter(|| native_7fbb84e8556931f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FBB84E8556931F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fbb84e8556931f0(regime);
                    bencher.iter(|| rust_7fbb84e8556931f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FBB84E8556931F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fbb84e8556931f0(regime);
                    bencher.iter(|| reference_7fbb84e8556931f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FBB89E855693A6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fbb89e855693a6f(regime);
                    bencher.iter(|| native_7fbb89e855693a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FBB89E855693A6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fbb89e855693a6f(regime);
                    bencher.iter(|| rust_7fbb89e855693a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FBB89E855693A6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fbb89e855693a6f(regime);
                    bencher.iter(|| reference_7fbb89e855693a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FCC40E855773197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fcc40e855773197(regime);
                    bencher.iter(|| native_7fcc40e855773197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FCC40E855773197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fcc40e855773197(regime);
                    bencher.iter(|| rust_7fcc40e855773197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FCC40E855773197.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fcc40e855773197(regime);
                    bencher.iter(|| reference_7fcc40e855773197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92399B4C88F4D71D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92399b4c88f4d71d(regime);
                    bencher.iter(|| native_92399b4c88f4d71d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92399B4C88F4D71D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92399b4c88f4d71d(regime);
                    bencher.iter(|| rust_92399b4c88f4d71d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92399B4C88F4D71D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92399b4c88f4d71d(regime);
                    bencher.iter(|| reference_92399b4c88f4d71d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A07874D89CD8F5F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a07874d89cd8f5f8(regime);
                    bencher.iter(|| native_a07874d89cd8f5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A07874D89CD8F5F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a07874d89cd8f5f8(regime);
                    bencher.iter(|| rust_a07874d89cd8f5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A07874D89CD8F5F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a07874d89cd8f5f8(regime);
                    bencher.iter(|| reference_a07874d89cd8f5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A15B407C80CA7378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a15b407c80ca7378(regime);
                    bencher.iter(|| native_a15b407c80ca7378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A15B407C80CA7378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a15b407c80ca7378(regime);
                    bencher.iter(|| rust_a15b407c80ca7378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A15B407C80CA7378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a15b407c80ca7378(regime);
                    bencher.iter(|| reference_a15b407c80ca7378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C86E599F3BA6DCFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c86e599f3ba6dcff(regime);
                    bencher.iter(|| native_c86e599f3ba6dcff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C86E599F3BA6DCFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c86e599f3ba6dcff(regime);
                    bencher.iter(|| rust_c86e599f3ba6dcff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C86E599F3BA6DCFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c86e599f3ba6dcff(regime);
                    bencher.iter(|| reference_c86e599f3ba6dcff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C873751BCD1E10D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c873751bcd1e10d3(regime);
                    bencher.iter(|| rust_c873751bcd1e10d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C873751BCD1E10D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c873751bcd1e10d3(regime);
                    bencher.iter(|| reference_c873751bcd1e10d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9629A146D6EB309.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9629a146d6eb309(regime);
                    bencher.iter(|| native_c9629a146d6eb309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9629A146D6EB309.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9629a146d6eb309(regime);
                    bencher.iter(|| rust_c9629a146d6eb309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9629A146D6EB309.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9629a146d6eb309(regime);
                    bencher.iter(|| reference_c9629a146d6eb309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFE574320DCE9758.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffe574320dce9758(regime);
                    bencher.iter(|| native_ffe574320dce9758(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFE574320DCE9758.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffe574320dce9758(regime);
                    bencher.iter(|| rust_ffe574320dce9758(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFE574320DCE9758.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffe574320dce9758(regime);
                    bencher.iter(|| reference_ffe574320dce9758(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C625D08C1B0CAB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c625d08c1b0cab8(regime);
                    bencher.iter(|| native_1c625d08c1b0cab8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C625D08C1B0CAB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c625d08c1b0cab8(regime);
                    bencher.iter(|| rust_1c625d08c1b0cab8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C625D08C1B0CAB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c625d08c1b0cab8(regime);
                    bencher.iter(|| reference_1c625d08c1b0cab8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B9D82A470D7E27C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b9d82a470d7e27c(regime);
                    bencher.iter(|| native_7b9d82a470d7e27c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B9D82A470D7E27C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b9d82a470d7e27c(regime);
                    bencher.iter(|| rust_7b9d82a470d7e27c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B9D82A470D7E27C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b9d82a470d7e27c(regime);
                    bencher.iter(|| reference_7b9d82a470d7e27c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28B6FA06BFA14A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28b6fa06bfa14a12(regime);
                    bencher.iter(|| native_28b6fa06bfa14a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28B6FA06BFA14A12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28b6fa06bfa14a12(regime);
                    bencher.iter(|| rust_28b6fa06bfa14a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28B6FA06BFA14A12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28b6fa06bfa14a12(regime);
                    bencher.iter(|| reference_28b6fa06bfa14a12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2609D62DCE50F333.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2609d62dce50f333(regime);
                    bencher.iter(|| native_2609d62dce50f333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2609D62DCE50F333.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2609d62dce50f333(regime);
                    bencher.iter(|| rust_2609d62dce50f333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2609D62DCE50F333.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2609d62dce50f333(regime);
                    bencher.iter(|| reference_2609d62dce50f333(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DAEFB92865581A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7daefb92865581a8(regime);
                    bencher.iter(|| native_7daefb92865581a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DAEFB92865581A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7daefb92865581a8(regime);
                    bencher.iter(|| rust_7daefb92865581a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DAEFB92865581A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7daefb92865581a8(regime);
                    bencher.iter(|| reference_7daefb92865581a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_868B62AE9DFB0B1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_868b62ae9dfb0b1e(regime);
                    bencher.iter(|| native_868b62ae9dfb0b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_868B62AE9DFB0B1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_868b62ae9dfb0b1e(regime);
                    bencher.iter(|| rust_868b62ae9dfb0b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_868B62AE9DFB0B1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_868b62ae9dfb0b1e(regime);
                    bencher.iter(|| reference_868b62ae9dfb0b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0CE53913779C3A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0ce53913779c3a8(regime);
                    bencher.iter(|| native_e0ce53913779c3a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0CE53913779C3A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0ce53913779c3a8(regime);
                    bencher.iter(|| rust_e0ce53913779c3a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0CE53913779C3A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0ce53913779c3a8(regime);
                    bencher.iter(|| reference_e0ce53913779c3a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F62186B2B07E1E2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f62186b2b07e1e2e(regime);
                    bencher.iter(|| native_f62186b2b07e1e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F62186B2B07E1E2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f62186b2b07e1e2e(regime);
                    bencher.iter(|| rust_f62186b2b07e1e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F62186B2B07E1E2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f62186b2b07e1e2e(regime);
                    bencher.iter(|| reference_f62186b2b07e1e2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CEACDB8F41CBB03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ceacdb8f41cbb03(regime);
                    bencher.iter(|| native_7ceacdb8f41cbb03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CEACDB8F41CBB03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ceacdb8f41cbb03(regime);
                    bencher.iter(|| rust_7ceacdb8f41cbb03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CEACDB8F41CBB03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ceacdb8f41cbb03(regime);
                    bencher.iter(|| reference_7ceacdb8f41cbb03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5F41A88C7387D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5f41a88c7387d1e(regime);
                    bencher.iter(|| native_d5f41a88c7387d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5F41A88C7387D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5f41a88c7387d1e(regime);
                    bencher.iter(|| rust_d5f41a88c7387d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F41A88C7387D1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f41a88c7387d1e(regime);
                    bencher.iter(|| reference_d5f41a88c7387d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_305AEEF4FF0E9F9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_305aeef4ff0e9f9e(regime);
                    bencher.iter(|| native_305aeef4ff0e9f9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_305AEEF4FF0E9F9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_305aeef4ff0e9f9e(regime);
                    bencher.iter(|| rust_305aeef4ff0e9f9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_305AEEF4FF0E9F9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_305aeef4ff0e9f9e(regime);
                    bencher.iter(|| reference_305aeef4ff0e9f9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_686B77D8747F2F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_686b77d8747f2f1f(regime);
                    bencher.iter(|| native_686b77d8747f2f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_686B77D8747F2F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_686b77d8747f2f1f(regime);
                    bencher.iter(|| rust_686b77d8747f2f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_686B77D8747F2F1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_686b77d8747f2f1f(regime);
                    bencher.iter(|| reference_686b77d8747f2f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8065C6FEF3C0DE21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8065c6fef3c0de21(regime);
                    bencher.iter(|| native_8065c6fef3c0de21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8065C6FEF3C0DE21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8065c6fef3c0de21(regime);
                    bencher.iter(|| rust_8065c6fef3c0de21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8065C6FEF3C0DE21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8065c6fef3c0de21(regime);
                    bencher.iter(|| reference_8065c6fef3c0de21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B7B9C3A5C072FE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b7b9c3a5c072fe1(regime);
                    bencher.iter(|| native_7b7b9c3a5c072fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B7B9C3A5C072FE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b7b9c3a5c072fe1(regime);
                    bencher.iter(|| rust_7b7b9c3a5c072fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B7B9C3A5C072FE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b7b9c3a5c072fe1(regime);
                    bencher.iter(|| reference_7b7b9c3a5c072fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE7769DBFA340682.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce7769dbfa340682(regime);
                    bencher.iter(|| native_ce7769dbfa340682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE7769DBFA340682.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce7769dbfa340682(regime);
                    bencher.iter(|| rust_ce7769dbfa340682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE7769DBFA340682.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce7769dbfa340682(regime);
                    bencher.iter(|| reference_ce7769dbfa340682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0BF30F62EB0FBAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0bf30f62eb0fbad(regime);
                    bencher.iter(|| native_f0bf30f62eb0fbad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0BF30F62EB0FBAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0bf30f62eb0fbad(regime);
                    bencher.iter(|| rust_f0bf30f62eb0fbad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0BF30F62EB0FBAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0bf30f62eb0fbad(regime);
                    bencher.iter(|| reference_f0bf30f62eb0fbad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F2628CA4182E527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f2628ca4182e527(regime);
                    bencher.iter(|| native_0f2628ca4182e527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F2628CA4182E527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f2628ca4182e527(regime);
                    bencher.iter(|| rust_0f2628ca4182e527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F2628CA4182E527.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f2628ca4182e527(regime);
                    bencher.iter(|| reference_0f2628ca4182e527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E09D907FDDA6F68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e09d907fdda6f68(regime);
                    bencher.iter(|| native_5e09d907fdda6f68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E09D907FDDA6F68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e09d907fdda6f68(regime);
                    bencher.iter(|| rust_5e09d907fdda6f68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E09D907FDDA6F68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e09d907fdda6f68(regime);
                    bencher.iter(|| reference_5e09d907fdda6f68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BEBB4C5B638F80B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bebb4c5b638f80b(regime);
                    bencher.iter(|| native_7bebb4c5b638f80b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BEBB4C5B638F80B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bebb4c5b638f80b(regime);
                    bencher.iter(|| rust_7bebb4c5b638f80b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BEBB4C5B638F80B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bebb4c5b638f80b(regime);
                    bencher.iter(|| reference_7bebb4c5b638f80b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80A41450AF1B7E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80a41450af1b7e90(regime);
                    bencher.iter(|| native_80a41450af1b7e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80A41450AF1B7E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80a41450af1b7e90(regime);
                    bencher.iter(|| rust_80a41450af1b7e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80A41450AF1B7E90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80a41450af1b7e90(regime);
                    bencher.iter(|| reference_80a41450af1b7e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2271BA49BEF3C15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2271ba49bef3c15c(regime);
                    bencher.iter(|| native_2271ba49bef3c15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2271BA49BEF3C15C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2271ba49bef3c15c(regime);
                    bencher.iter(|| rust_2271ba49bef3c15c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2271BA49BEF3C15C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2271ba49bef3c15c(regime);
                    bencher.iter(|| reference_2271ba49bef3c15c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7FBB48E85568CBFC , RUST_7FBB48E85568CBFC , REFERENCE_7FBB48E85568CBFC , NATIVE_7FBB84E8556931F0 , RUST_7FBB84E8556931F0 , REFERENCE_7FBB84E8556931F0 , NATIVE_7FBB89E855693A6F , RUST_7FBB89E855693A6F , REFERENCE_7FBB89E855693A6F , NATIVE_7FCC40E855773197 , RUST_7FCC40E855773197 , REFERENCE_7FCC40E855773197 , NATIVE_92399B4C88F4D71D , RUST_92399B4C88F4D71D , REFERENCE_92399B4C88F4D71D , NATIVE_A07874D89CD8F5F8 , RUST_A07874D89CD8F5F8 , REFERENCE_A07874D89CD8F5F8 , NATIVE_A15B407C80CA7378 , RUST_A15B407C80CA7378 , REFERENCE_A15B407C80CA7378 , NATIVE_C86E599F3BA6DCFF , RUST_C86E599F3BA6DCFF , REFERENCE_C86E599F3BA6DCFF , RUST_C873751BCD1E10D3 , REFERENCE_C873751BCD1E10D3 , NATIVE_C9629A146D6EB309 , RUST_C9629A146D6EB309 , REFERENCE_C9629A146D6EB309 , NATIVE_FFE574320DCE9758 , RUST_FFE574320DCE9758 , REFERENCE_FFE574320DCE9758 , NATIVE_1C625D08C1B0CAB8 , RUST_1C625D08C1B0CAB8 , REFERENCE_1C625D08C1B0CAB8 , NATIVE_7B9D82A470D7E27C , RUST_7B9D82A470D7E27C , REFERENCE_7B9D82A470D7E27C , NATIVE_28B6FA06BFA14A12 , RUST_28B6FA06BFA14A12 , REFERENCE_28B6FA06BFA14A12 , NATIVE_2609D62DCE50F333 , RUST_2609D62DCE50F333 , REFERENCE_2609D62DCE50F333 , NATIVE_7DAEFB92865581A8 , RUST_7DAEFB92865581A8 , REFERENCE_7DAEFB92865581A8 , NATIVE_868B62AE9DFB0B1E , RUST_868B62AE9DFB0B1E , REFERENCE_868B62AE9DFB0B1E , NATIVE_E0CE53913779C3A8 , RUST_E0CE53913779C3A8 , REFERENCE_E0CE53913779C3A8 , NATIVE_F62186B2B07E1E2E , RUST_F62186B2B07E1E2E , REFERENCE_F62186B2B07E1E2E , NATIVE_7CEACDB8F41CBB03 , RUST_7CEACDB8F41CBB03 , REFERENCE_7CEACDB8F41CBB03 , NATIVE_D5F41A88C7387D1E , RUST_D5F41A88C7387D1E , REFERENCE_D5F41A88C7387D1E , NATIVE_305AEEF4FF0E9F9E , RUST_305AEEF4FF0E9F9E , REFERENCE_305AEEF4FF0E9F9E , NATIVE_686B77D8747F2F1F , RUST_686B77D8747F2F1F , REFERENCE_686B77D8747F2F1F , NATIVE_8065C6FEF3C0DE21 , RUST_8065C6FEF3C0DE21 , REFERENCE_8065C6FEF3C0DE21 , NATIVE_7B7B9C3A5C072FE1 , RUST_7B7B9C3A5C072FE1 , REFERENCE_7B7B9C3A5C072FE1 , NATIVE_CE7769DBFA340682 , RUST_CE7769DBFA340682 , REFERENCE_CE7769DBFA340682 , NATIVE_F0BF30F62EB0FBAD , RUST_F0BF30F62EB0FBAD , REFERENCE_F0BF30F62EB0FBAD , NATIVE_0F2628CA4182E527 , RUST_0F2628CA4182E527 , REFERENCE_0F2628CA4182E527 , NATIVE_5E09D907FDDA6F68 , RUST_5E09D907FDDA6F68 , REFERENCE_5E09D907FDDA6F68 , NATIVE_7BEBB4C5B638F80B , RUST_7BEBB4C5B638F80B , REFERENCE_7BEBB4C5B638F80B , NATIVE_80A41450AF1B7E90 , RUST_80A41450AF1B7E90 , REFERENCE_80A41450AF1B7E90 , NATIVE_2271BA49BEF3C15C , RUST_2271BA49BEF3C15C , REFERENCE_2271BA49BEF3C15C] , } , } ,);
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
