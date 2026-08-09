//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_001";
regexity::regex!(Native0, "[a-z_]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[a-z_]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "b|p", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "b|p", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[ -,\\.\\/:-@\\[\\]\\^`\\{-~]",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[ -,\\.\\/:-@\\[\\]\\^`\\{-~]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\t\\n\\f\\r\\v]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\t\\n\\f\\r\\v]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[+/=]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[+/=]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[&<]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[&<]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\\\\"']", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\\\\"']", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "['\"]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "['\"]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[:.]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[:.]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[\\u0000-\\u001f\\u007f]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[\\u0000-\\u001f\\u007f]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[?#@]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[?#@]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[+wa]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[+wa]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[!'()*]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[!'()*]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[={}]", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[={}]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[89]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[89]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[\"'*]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[\"'*]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[A-Z]", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[A-Z]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\\\/:*?\"<>|#]", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\\\/:*?\"<>|#]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[.a-zA-Z0-9_]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[.a-zA-Z0-9_]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[gy]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[gy]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[\\n\\t ()'\"\\\\]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[\\n\\t ()'\"\\\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[?#]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[?#]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[/?#]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[/?#]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[\"'&<>]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[\"'&<>]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\\\|\\/", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\\\|\\/", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[dgimsuvy]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[dgimsuvy]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[<>]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[<>]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[&\"<>]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[&\"<>]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[<>:\"\\\\|?*]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[<>:\"\\\\|?*]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[a-z]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[a-z]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[{}`]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[{}`]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[\\/\\\\]", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[\\/\\\\]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6208usize,
        id: "0072ae2eba635446",
        pattern: "[a-z_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/object/property-path/src/token/Identifier.ts",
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
        index: 13132usize,
        id: "00803019137541f1",
        pattern: "b|p",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/tsl/TSLCore.js",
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
        index: 5291usize,
        id: "0d29dc2a4c7040e6",
        pattern: "[ -,\\.\\/:-@\\[\\]\\^`\\{-~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/transitions/cssesc.ts",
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
        index: 5753usize,
        id: "1056c70cbd4c48e9",
        pattern: "[\\t\\n\\f\\r\\v]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 5413usize,
        id: "10e73a5f3e5c1732",
        pattern: "[+/=]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/extension/src/ui/authToken.tsx",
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
        index: 5363usize,
        id: "1137c0663cccdcff",
        pattern: "[&<]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 5645usize,
        id: "11a9a2c4dfacc7f0",
        pattern: "[\\\\\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/index.ts",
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
        index: 5370usize,
        id: "1a032d6641d1aa46",
        pattern: "['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 5526usize,
        id: "1f074865b3b92455",
        pattern: "[:.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/annotateView.tsx",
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
        index: 5773usize,
        id: "2475b193a20b7c81",
        pattern: "[\\u0000-\\u001f\\u007f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/index.ts",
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
        index: 5549usize,
        id: "295b41faf917e273",
        pattern: "[?#@]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/crypto/shasums-file/src/diskCache.ts",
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
        index: 5415usize,
        id: "2ab7825e2aaaf5ce",
        pattern: "[+wa]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-pnpify/sources/NodeModulesFS.ts",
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
        index: 5320usize,
        id: "2e28102de556a280",
        pattern: "[!'()*]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/optimizers/data-url/src/DataURLOptimizer.js",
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
        index: 5546usize,
        id: "2ff42a0af396f4c8",
        pattern: "[={}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/cli/run/commandPlugins.ts",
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
        index: 5524usize,
        id: "31589665be60c430",
        pattern: "[89]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
        index: 5328usize,
        id: "33dafe9854fde518",
        pattern: "[\"'*]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/loc.js",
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
        index: 5574usize,
        id: "35c669bc31f69d65",
        pattern: "[A-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/data.js",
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
        index: 5655usize,
        id: "39f3be452180d138",
        pattern: "[\\\\/:*?\"<>|#]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/path/src/index.ts",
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
        index: 5463usize,
        id: "3ac68d272dd2e802",
        pattern: "[.a-zA-Z0-9_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 6215usize,
        id: "43dd6d677b60cac5",
        pattern: "[gy]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/fetching/binary-fetcher/src/index.ts",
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
        index: 5688usize,
        id: "47e236a4322a88a9",
        pattern: "[\\n\\t ()'\"\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssUrlDependency.js",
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
        index: 5550usize,
        id: "4af65165ccc8a96b",
        pattern: "[?#]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Compiler.js",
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
        index: 5468usize,
        id: "4b4986806fc02b1c",
        pattern: "[/?#]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/dashboard.tsx",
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
        index: 5327usize,
        id: "4c7cede1488d30f2",
        pattern: "[\"'&<>]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/escapeHtml.ts",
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
        index: 7556usize,
        id: "5037143a14163f5e",
        pattern: "\\\\|\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/workspace/injected-deps-syncer/src/DirPatcher.ts",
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
        index: 6211usize,
        id: "50f75a29d9ba1d67",
        pattern: "[dgimsuvy]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/selectorParser.ts",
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
        index: 5542usize,
        id: "53953a65d1a75b7b",
        pattern: "[<>]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
        index: 5359usize,
        id: "54aaaa5958aff323",
        pattern: "[&\"<>]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/web/src/ansi2html.ts",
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
        index: 5540usize,
        id: "5fe28b02fc864534",
        pattern: "[<>:\"\\\\|?*]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 6195usize,
        id: "5fe76ac8330a3f65",
        pattern: "[a-z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/Makefile.js",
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
        index: 6222usize,
        id: "6bfd1dede9840739",
        pattern: "[{}`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 5626usize,
        id: "6f81984ef712128e",
        pattern: "[\\/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/perf.js",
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
    fn setup_rust_0072ae2eba635446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0072AE2EBA635446, GROUP_NAME, "count_rust_a_z_0072ae2eba635446")]
    #[bench::empty(args = (0usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0072ae2eba635446)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0072ae2eba635446)]
    fn rust_0072ae2eba635446(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0072ae2eba635446"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0072ae2eba635446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0072AE2EBA635446,
        GROUP_NAME,
        "count_rust_a_z_0072ae2eba635446"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0072ae2eba635446)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0072ae2eba635446)]
    fn reference_0072ae2eba635446(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0072ae2eba635446"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00803019137541f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_00803019137541F1, GROUP_NAME, "count_rust_b_p_00803019137541f1")]
    #[bench::empty(args = (0usize), setup = setup_rust_00803019137541f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00803019137541f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00803019137541f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00803019137541f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00803019137541f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00803019137541f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00803019137541f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00803019137541f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00803019137541f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00803019137541f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00803019137541f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00803019137541f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00803019137541f1)]
    fn rust_00803019137541f1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00803019137541f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00803019137541f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00803019137541F1,
        GROUP_NAME,
        "count_rust_b_p_00803019137541f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00803019137541f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00803019137541f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00803019137541f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00803019137541f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00803019137541f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00803019137541f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00803019137541f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00803019137541f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00803019137541f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00803019137541f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00803019137541f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00803019137541f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00803019137541f1)]
    fn reference_00803019137541f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00803019137541f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d29dc2a4c7040e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D29DC2A4C7040E6,
        GROUP_NAME,
        "count_rust_pattern_0d29dc2a4c7040e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d29dc2a4c7040e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d29dc2a4c7040e6)]
    fn rust_0d29dc2a4c7040e6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d29dc2a4c7040e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d29dc2a4c7040e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D29DC2A4C7040E6,
        GROUP_NAME,
        "count_rust_pattern_0d29dc2a4c7040e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d29dc2a4c7040e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d29dc2a4c7040e6)]
    fn reference_0d29dc2a4c7040e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d29dc2a4c7040e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1056c70cbd4c48e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1056C70CBD4C48E9,
        GROUP_NAME,
        "count_rust_t_n_f_r_1056c70cbd4c48e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1056c70cbd4c48e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1056c70cbd4c48e9)]
    fn rust_1056c70cbd4c48e9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1056c70cbd4c48e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1056c70cbd4c48e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1056C70CBD4C48E9,
        GROUP_NAME,
        "count_rust_t_n_f_r_1056c70cbd4c48e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1056c70cbd4c48e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1056c70cbd4c48e9)]
    fn reference_1056c70cbd4c48e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1056c70cbd4c48e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10e73a5f3e5c1732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10E73A5F3E5C1732,
        GROUP_NAME,
        "count_rust_pattern_10e73a5f3e5c1732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10e73a5f3e5c1732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10e73a5f3e5c1732)]
    fn rust_10e73a5f3e5c1732(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10e73a5f3e5c1732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10e73a5f3e5c1732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10E73A5F3E5C1732,
        GROUP_NAME,
        "count_rust_pattern_10e73a5f3e5c1732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10e73a5f3e5c1732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10e73a5f3e5c1732)]
    fn reference_10e73a5f3e5c1732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10e73a5f3e5c1732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1137c0663cccdcff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1137C0663CCCDCFF,
        GROUP_NAME,
        "count_rust_pattern_1137c0663cccdcff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1137c0663cccdcff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1137c0663cccdcff)]
    fn rust_1137c0663cccdcff(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1137c0663cccdcff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1137c0663cccdcff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1137C0663CCCDCFF,
        GROUP_NAME,
        "count_rust_pattern_1137c0663cccdcff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1137c0663cccdcff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1137c0663cccdcff)]
    fn reference_1137c0663cccdcff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1137c0663cccdcff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11a9a2c4dfacc7f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11A9A2C4DFACC7F0,
        GROUP_NAME,
        "count_rust_pattern_11a9a2c4dfacc7f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11a9a2c4dfacc7f0)]
    fn rust_11a9a2c4dfacc7f0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11a9a2c4dfacc7f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11a9a2c4dfacc7f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11A9A2C4DFACC7F0,
        GROUP_NAME,
        "count_rust_pattern_11a9a2c4dfacc7f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11a9a2c4dfacc7f0)]
    fn reference_11a9a2c4dfacc7f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11a9a2c4dfacc7f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a032d6641d1aa46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A032D6641D1AA46,
        GROUP_NAME,
        "count_rust_pattern_1a032d6641d1aa46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a032d6641d1aa46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a032d6641d1aa46)]
    fn rust_1a032d6641d1aa46(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a032d6641d1aa46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a032d6641d1aa46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A032D6641D1AA46,
        GROUP_NAME,
        "count_rust_pattern_1a032d6641d1aa46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a032d6641d1aa46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a032d6641d1aa46)]
    fn reference_1a032d6641d1aa46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a032d6641d1aa46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f074865b3b92455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F074865B3B92455,
        GROUP_NAME,
        "count_rust_pattern_1f074865b3b92455"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f074865b3b92455)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f074865b3b92455)]
    fn rust_1f074865b3b92455(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f074865b3b92455"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f074865b3b92455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F074865B3B92455,
        GROUP_NAME,
        "count_rust_pattern_1f074865b3b92455"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f074865b3b92455)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f074865b3b92455)]
    fn reference_1f074865b3b92455(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f074865b3b92455"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2475b193a20b7c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2475B193A20B7C81,
        GROUP_NAME,
        "count_rust_u0000_u001f_u007f_2475b193a20b7c81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2475b193a20b7c81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2475b193a20b7c81)]
    fn rust_2475b193a20b7c81(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2475b193a20b7c81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2475b193a20b7c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2475B193A20B7C81,
        GROUP_NAME,
        "count_rust_u0000_u001f_u007f_2475b193a20b7c81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2475b193a20b7c81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2475b193a20b7c81)]
    fn reference_2475b193a20b7c81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2475b193a20b7c81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_295b41faf917e273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_295B41FAF917E273,
        GROUP_NAME,
        "count_rust_pattern_295b41faf917e273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_295b41faf917e273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_295b41faf917e273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_295b41faf917e273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_295b41faf917e273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_295b41faf917e273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_295b41faf917e273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_295b41faf917e273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_295b41faf917e273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_295b41faf917e273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_295b41faf917e273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_295b41faf917e273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_295b41faf917e273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_295b41faf917e273)]
    fn rust_295b41faf917e273(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_295b41faf917e273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_295b41faf917e273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_295B41FAF917E273,
        GROUP_NAME,
        "count_rust_pattern_295b41faf917e273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_295b41faf917e273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_295b41faf917e273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_295b41faf917e273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_295b41faf917e273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_295b41faf917e273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_295b41faf917e273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_295b41faf917e273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_295b41faf917e273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_295b41faf917e273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_295b41faf917e273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_295b41faf917e273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_295b41faf917e273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_295b41faf917e273)]
    fn reference_295b41faf917e273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_295b41faf917e273"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ab7825e2aaaf5ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2AB7825E2AAAF5CE, GROUP_NAME, "count_rust_wa_2ab7825e2aaaf5ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ab7825e2aaaf5ce)]
    fn rust_2ab7825e2aaaf5ce(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ab7825e2aaaf5ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ab7825e2aaaf5ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AB7825E2AAAF5CE,
        GROUP_NAME,
        "count_rust_wa_2ab7825e2aaaf5ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ab7825e2aaaf5ce)]
    fn reference_2ab7825e2aaaf5ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ab7825e2aaaf5ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e28102de556a280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E28102DE556A280,
        GROUP_NAME,
        "count_rust_pattern_2e28102de556a280"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e28102de556a280)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e28102de556a280)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e28102de556a280)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e28102de556a280)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e28102de556a280)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e28102de556a280)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e28102de556a280)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e28102de556a280)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e28102de556a280)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e28102de556a280)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e28102de556a280)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e28102de556a280)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e28102de556a280)]
    fn rust_2e28102de556a280(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e28102de556a280"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e28102de556a280(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E28102DE556A280,
        GROUP_NAME,
        "count_rust_pattern_2e28102de556a280"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e28102de556a280)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e28102de556a280)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e28102de556a280)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e28102de556a280)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e28102de556a280)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e28102de556a280)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e28102de556a280)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e28102de556a280)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e28102de556a280)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e28102de556a280)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e28102de556a280)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e28102de556a280)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e28102de556a280)]
    fn reference_2e28102de556a280(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e28102de556a280"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ff42a0af396f4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FF42A0AF396F4C8,
        GROUP_NAME,
        "count_rust_pattern_2ff42a0af396f4c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ff42a0af396f4c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ff42a0af396f4c8)]
    fn rust_2ff42a0af396f4c8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ff42a0af396f4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ff42a0af396f4c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FF42A0AF396F4C8,
        GROUP_NAME,
        "count_rust_pattern_2ff42a0af396f4c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ff42a0af396f4c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ff42a0af396f4c8)]
    fn reference_2ff42a0af396f4c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ff42a0af396f4c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31589665be60c430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31589665BE60C430, GROUP_NAME, "count_rust_89_31589665be60c430")]
    #[bench::empty(args = (0usize), setup = setup_rust_31589665be60c430)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31589665be60c430)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31589665be60c430)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31589665be60c430)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31589665be60c430)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31589665be60c430)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31589665be60c430)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31589665be60c430)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31589665be60c430)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31589665be60c430)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31589665be60c430)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31589665be60c430)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31589665be60c430)]
    fn rust_31589665be60c430(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31589665be60c430"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31589665be60c430(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31589665BE60C430,
        GROUP_NAME,
        "count_rust_89_31589665be60c430"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31589665be60c430)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31589665be60c430)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31589665be60c430)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31589665be60c430)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31589665be60c430)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31589665be60c430)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31589665be60c430)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31589665be60c430)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31589665be60c430)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31589665be60c430)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31589665be60c430)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31589665be60c430)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31589665be60c430)]
    fn reference_31589665be60c430(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31589665be60c430"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33dafe9854fde518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33DAFE9854FDE518,
        GROUP_NAME,
        "count_rust_pattern_33dafe9854fde518"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33dafe9854fde518)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33dafe9854fde518)]
    fn rust_33dafe9854fde518(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33dafe9854fde518"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33dafe9854fde518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33DAFE9854FDE518,
        GROUP_NAME,
        "count_rust_pattern_33dafe9854fde518"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33dafe9854fde518)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33dafe9854fde518)]
    fn reference_33dafe9854fde518(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33dafe9854fde518"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35c669bc31f69d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_35C669BC31F69D65, GROUP_NAME, "count_rust_a_z_35c669bc31f69d65")]
    #[bench::empty(args = (0usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35c669bc31f69d65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35c669bc31f69d65)]
    fn rust_35c669bc31f69d65(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35c669bc31f69d65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35c669bc31f69d65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35C669BC31F69D65,
        GROUP_NAME,
        "count_rust_a_z_35c669bc31f69d65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35c669bc31f69d65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35c669bc31f69d65)]
    fn reference_35c669bc31f69d65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35c669bc31f69d65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39f3be452180d138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39F3BE452180D138,
        GROUP_NAME,
        "count_rust_pattern_39f3be452180d138"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39f3be452180d138)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39f3be452180d138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39f3be452180d138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39f3be452180d138)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39f3be452180d138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39f3be452180d138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39f3be452180d138)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39f3be452180d138)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39f3be452180d138)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39f3be452180d138)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39f3be452180d138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39f3be452180d138)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39f3be452180d138)]
    fn rust_39f3be452180d138(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39f3be452180d138"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39f3be452180d138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39F3BE452180D138,
        GROUP_NAME,
        "count_rust_pattern_39f3be452180d138"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39f3be452180d138)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39f3be452180d138)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39f3be452180d138)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39f3be452180d138)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39f3be452180d138)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39f3be452180d138)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39f3be452180d138)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39f3be452180d138)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39f3be452180d138)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39f3be452180d138)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39f3be452180d138)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39f3be452180d138)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39f3be452180d138)]
    fn reference_39f3be452180d138(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39f3be452180d138"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ac68d272dd2e802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AC68D272DD2E802,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3ac68d272dd2e802"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ac68d272dd2e802)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ac68d272dd2e802)]
    fn rust_3ac68d272dd2e802(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ac68d272dd2e802"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ac68d272dd2e802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AC68D272DD2E802,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3ac68d272dd2e802"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ac68d272dd2e802)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ac68d272dd2e802)]
    fn reference_3ac68d272dd2e802(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ac68d272dd2e802"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43dd6d677b60cac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_43DD6D677B60CAC5, GROUP_NAME, "count_rust_gy_43dd6d677b60cac5")]
    #[bench::empty(args = (0usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43dd6d677b60cac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43dd6d677b60cac5)]
    fn rust_43dd6d677b60cac5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43dd6d677b60cac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43dd6d677b60cac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43DD6D677B60CAC5,
        GROUP_NAME,
        "count_rust_gy_43dd6d677b60cac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43dd6d677b60cac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43dd6d677b60cac5)]
    fn reference_43dd6d677b60cac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43dd6d677b60cac5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47e236a4322a88a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47E236A4322A88A9, GROUP_NAME, "count_rust_n_t_47e236a4322a88a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47e236a4322a88a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47e236a4322a88a9)]
    fn rust_47e236a4322a88a9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47e236a4322a88a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47e236a4322a88a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47E236A4322A88A9,
        GROUP_NAME,
        "count_rust_n_t_47e236a4322a88a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47e236a4322a88a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47e236a4322a88a9)]
    fn reference_47e236a4322a88a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47e236a4322a88a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4af65165ccc8a96b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AF65165CCC8A96B,
        GROUP_NAME,
        "count_rust_pattern_4af65165ccc8a96b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4af65165ccc8a96b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4af65165ccc8a96b)]
    fn rust_4af65165ccc8a96b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4af65165ccc8a96b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4af65165ccc8a96b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AF65165CCC8A96B,
        GROUP_NAME,
        "count_rust_pattern_4af65165ccc8a96b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4af65165ccc8a96b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4af65165ccc8a96b)]
    fn reference_4af65165ccc8a96b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4af65165ccc8a96b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b4986806fc02b1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B4986806FC02B1C,
        GROUP_NAME,
        "count_rust_pattern_4b4986806fc02b1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b4986806fc02b1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b4986806fc02b1c)]
    fn rust_4b4986806fc02b1c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b4986806fc02b1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b4986806fc02b1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B4986806FC02B1C,
        GROUP_NAME,
        "count_rust_pattern_4b4986806fc02b1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b4986806fc02b1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b4986806fc02b1c)]
    fn reference_4b4986806fc02b1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b4986806fc02b1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c7cede1488d30f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C7CEDE1488D30F2,
        GROUP_NAME,
        "count_rust_pattern_4c7cede1488d30f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c7cede1488d30f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c7cede1488d30f2)]
    fn rust_4c7cede1488d30f2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c7cede1488d30f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c7cede1488d30f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C7CEDE1488D30F2,
        GROUP_NAME,
        "count_rust_pattern_4c7cede1488d30f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c7cede1488d30f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c7cede1488d30f2)]
    fn reference_4c7cede1488d30f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c7cede1488d30f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5037143a14163f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5037143A14163F5E,
        GROUP_NAME,
        "count_rust_pattern_5037143a14163f5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5037143a14163f5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5037143a14163f5e)]
    fn rust_5037143a14163f5e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5037143a14163f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5037143a14163f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5037143A14163F5E,
        GROUP_NAME,
        "count_rust_pattern_5037143a14163f5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5037143a14163f5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5037143a14163f5e)]
    fn reference_5037143a14163f5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5037143a14163f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50f75a29d9ba1d67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50F75A29D9BA1D67,
        GROUP_NAME,
        "count_rust_dgimsuvy_50f75a29d9ba1d67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50f75a29d9ba1d67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50f75a29d9ba1d67)]
    fn rust_50f75a29d9ba1d67(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50f75a29d9ba1d67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50f75a29d9ba1d67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50F75A29D9BA1D67,
        GROUP_NAME,
        "count_rust_dgimsuvy_50f75a29d9ba1d67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50f75a29d9ba1d67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50f75a29d9ba1d67)]
    fn reference_50f75a29d9ba1d67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50f75a29d9ba1d67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53953a65d1a75b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53953A65D1A75B7B,
        GROUP_NAME,
        "count_rust_pattern_53953a65d1a75b7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53953a65d1a75b7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53953a65d1a75b7b)]
    fn rust_53953a65d1a75b7b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53953a65d1a75b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53953a65d1a75b7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53953A65D1A75B7B,
        GROUP_NAME,
        "count_rust_pattern_53953a65d1a75b7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53953a65d1a75b7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53953a65d1a75b7b)]
    fn reference_53953a65d1a75b7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53953a65d1a75b7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54aaaa5958aff323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54AAAA5958AFF323,
        GROUP_NAME,
        "count_rust_pattern_54aaaa5958aff323"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54aaaa5958aff323)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54aaaa5958aff323)]
    fn rust_54aaaa5958aff323(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54aaaa5958aff323"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54aaaa5958aff323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54AAAA5958AFF323,
        GROUP_NAME,
        "count_rust_pattern_54aaaa5958aff323"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54aaaa5958aff323)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54aaaa5958aff323)]
    fn reference_54aaaa5958aff323(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54aaaa5958aff323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fe28b02fc864534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FE28B02FC864534,
        GROUP_NAME,
        "count_rust_pattern_5fe28b02fc864534"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fe28b02fc864534)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fe28b02fc864534)]
    fn rust_5fe28b02fc864534(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fe28b02fc864534"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fe28b02fc864534(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FE28B02FC864534,
        GROUP_NAME,
        "count_rust_pattern_5fe28b02fc864534"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fe28b02fc864534)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fe28b02fc864534)]
    fn reference_5fe28b02fc864534(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fe28b02fc864534"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fe76ac8330a3f65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5FE76AC8330A3F65, GROUP_NAME, "count_rust_a_z_5fe76ac8330a3f65")]
    #[bench::empty(args = (0usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fe76ac8330a3f65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fe76ac8330a3f65)]
    fn rust_5fe76ac8330a3f65(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fe76ac8330a3f65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fe76ac8330a3f65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FE76AC8330A3F65,
        GROUP_NAME,
        "count_rust_a_z_5fe76ac8330a3f65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fe76ac8330a3f65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fe76ac8330a3f65)]
    fn reference_5fe76ac8330a3f65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fe76ac8330a3f65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bfd1dede9840739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BFD1DEDE9840739,
        GROUP_NAME,
        "count_rust_pattern_6bfd1dede9840739"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bfd1dede9840739)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bfd1dede9840739)]
    fn rust_6bfd1dede9840739(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bfd1dede9840739"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bfd1dede9840739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BFD1DEDE9840739,
        GROUP_NAME,
        "count_rust_pattern_6bfd1dede9840739"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bfd1dede9840739)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bfd1dede9840739)]
    fn reference_6bfd1dede9840739(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bfd1dede9840739"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f81984ef712128e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F81984EF712128E,
        GROUP_NAME,
        "count_rust_pattern_6f81984ef712128e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f81984ef712128e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f81984ef712128e)]
    fn rust_6f81984ef712128e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f81984ef712128e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f81984ef712128e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F81984EF712128E,
        GROUP_NAME,
        "count_rust_pattern_6f81984ef712128e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f81984ef712128e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f81984ef712128e)]
    fn reference_6f81984ef712128e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f81984ef712128e"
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
                criterion::BenchmarkId::new(RUST_0072AE2EBA635446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0072ae2eba635446(regime);
                    bencher.iter(|| rust_0072ae2eba635446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0072AE2EBA635446.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0072ae2eba635446(regime);
                    bencher.iter(|| reference_0072ae2eba635446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00803019137541F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00803019137541f1(regime);
                    bencher.iter(|| rust_00803019137541f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00803019137541F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00803019137541f1(regime);
                    bencher.iter(|| reference_00803019137541f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D29DC2A4C7040E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d29dc2a4c7040e6(regime);
                    bencher.iter(|| rust_0d29dc2a4c7040e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D29DC2A4C7040E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d29dc2a4c7040e6(regime);
                    bencher.iter(|| reference_0d29dc2a4c7040e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1056C70CBD4C48E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1056c70cbd4c48e9(regime);
                    bencher.iter(|| rust_1056c70cbd4c48e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1056C70CBD4C48E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1056c70cbd4c48e9(regime);
                    bencher.iter(|| reference_1056c70cbd4c48e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10E73A5F3E5C1732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10e73a5f3e5c1732(regime);
                    bencher.iter(|| rust_10e73a5f3e5c1732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10E73A5F3E5C1732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10e73a5f3e5c1732(regime);
                    bencher.iter(|| reference_10e73a5f3e5c1732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1137C0663CCCDCFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1137c0663cccdcff(regime);
                    bencher.iter(|| rust_1137c0663cccdcff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1137C0663CCCDCFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1137c0663cccdcff(regime);
                    bencher.iter(|| reference_1137c0663cccdcff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11A9A2C4DFACC7F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11a9a2c4dfacc7f0(regime);
                    bencher.iter(|| rust_11a9a2c4dfacc7f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11A9A2C4DFACC7F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11a9a2c4dfacc7f0(regime);
                    bencher.iter(|| reference_11a9a2c4dfacc7f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A032D6641D1AA46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a032d6641d1aa46(regime);
                    bencher.iter(|| rust_1a032d6641d1aa46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A032D6641D1AA46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a032d6641d1aa46(regime);
                    bencher.iter(|| reference_1a032d6641d1aa46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F074865B3B92455.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f074865b3b92455(regime);
                    bencher.iter(|| rust_1f074865b3b92455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F074865B3B92455.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f074865b3b92455(regime);
                    bencher.iter(|| reference_1f074865b3b92455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2475B193A20B7C81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2475b193a20b7c81(regime);
                    bencher.iter(|| rust_2475b193a20b7c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2475B193A20B7C81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2475b193a20b7c81(regime);
                    bencher.iter(|| reference_2475b193a20b7c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_295B41FAF917E273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_295b41faf917e273(regime);
                    bencher.iter(|| rust_295b41faf917e273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_295B41FAF917E273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_295b41faf917e273(regime);
                    bencher.iter(|| reference_295b41faf917e273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AB7825E2AAAF5CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ab7825e2aaaf5ce(regime);
                    bencher.iter(|| rust_2ab7825e2aaaf5ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AB7825E2AAAF5CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ab7825e2aaaf5ce(regime);
                    bencher.iter(|| reference_2ab7825e2aaaf5ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E28102DE556A280.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e28102de556a280(regime);
                    bencher.iter(|| rust_2e28102de556a280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E28102DE556A280.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e28102de556a280(regime);
                    bencher.iter(|| reference_2e28102de556a280(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FF42A0AF396F4C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ff42a0af396f4c8(regime);
                    bencher.iter(|| rust_2ff42a0af396f4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FF42A0AF396F4C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ff42a0af396f4c8(regime);
                    bencher.iter(|| reference_2ff42a0af396f4c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31589665BE60C430.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31589665be60c430(regime);
                    bencher.iter(|| rust_31589665be60c430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31589665BE60C430.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31589665be60c430(regime);
                    bencher.iter(|| reference_31589665be60c430(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33DAFE9854FDE518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33dafe9854fde518(regime);
                    bencher.iter(|| rust_33dafe9854fde518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33DAFE9854FDE518.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33dafe9854fde518(regime);
                    bencher.iter(|| reference_33dafe9854fde518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35C669BC31F69D65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35c669bc31f69d65(regime);
                    bencher.iter(|| rust_35c669bc31f69d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35C669BC31F69D65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35c669bc31f69d65(regime);
                    bencher.iter(|| reference_35c669bc31f69d65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39F3BE452180D138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39f3be452180d138(regime);
                    bencher.iter(|| rust_39f3be452180d138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39F3BE452180D138.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39f3be452180d138(regime);
                    bencher.iter(|| reference_39f3be452180d138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AC68D272DD2E802.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ac68d272dd2e802(regime);
                    bencher.iter(|| rust_3ac68d272dd2e802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AC68D272DD2E802.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ac68d272dd2e802(regime);
                    bencher.iter(|| reference_3ac68d272dd2e802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43DD6D677B60CAC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43dd6d677b60cac5(regime);
                    bencher.iter(|| rust_43dd6d677b60cac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43DD6D677B60CAC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43dd6d677b60cac5(regime);
                    bencher.iter(|| reference_43dd6d677b60cac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47E236A4322A88A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47e236a4322a88a9(regime);
                    bencher.iter(|| rust_47e236a4322a88a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47E236A4322A88A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47e236a4322a88a9(regime);
                    bencher.iter(|| reference_47e236a4322a88a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AF65165CCC8A96B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4af65165ccc8a96b(regime);
                    bencher.iter(|| rust_4af65165ccc8a96b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AF65165CCC8A96B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4af65165ccc8a96b(regime);
                    bencher.iter(|| reference_4af65165ccc8a96b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B4986806FC02B1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b4986806fc02b1c(regime);
                    bencher.iter(|| rust_4b4986806fc02b1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B4986806FC02B1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b4986806fc02b1c(regime);
                    bencher.iter(|| reference_4b4986806fc02b1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C7CEDE1488D30F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c7cede1488d30f2(regime);
                    bencher.iter(|| rust_4c7cede1488d30f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C7CEDE1488D30F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c7cede1488d30f2(regime);
                    bencher.iter(|| reference_4c7cede1488d30f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5037143A14163F5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5037143a14163f5e(regime);
                    bencher.iter(|| rust_5037143a14163f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5037143A14163F5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5037143a14163f5e(regime);
                    bencher.iter(|| reference_5037143a14163f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50F75A29D9BA1D67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50f75a29d9ba1d67(regime);
                    bencher.iter(|| rust_50f75a29d9ba1d67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50F75A29D9BA1D67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50f75a29d9ba1d67(regime);
                    bencher.iter(|| reference_50f75a29d9ba1d67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53953A65D1A75B7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53953a65d1a75b7b(regime);
                    bencher.iter(|| rust_53953a65d1a75b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53953A65D1A75B7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53953a65d1a75b7b(regime);
                    bencher.iter(|| reference_53953a65d1a75b7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54AAAA5958AFF323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54aaaa5958aff323(regime);
                    bencher.iter(|| rust_54aaaa5958aff323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54AAAA5958AFF323.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54aaaa5958aff323(regime);
                    bencher.iter(|| reference_54aaaa5958aff323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FE28B02FC864534.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fe28b02fc864534(regime);
                    bencher.iter(|| rust_5fe28b02fc864534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FE28B02FC864534.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fe28b02fc864534(regime);
                    bencher.iter(|| reference_5fe28b02fc864534(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FE76AC8330A3F65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fe76ac8330a3f65(regime);
                    bencher.iter(|| rust_5fe76ac8330a3f65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FE76AC8330A3F65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fe76ac8330a3f65(regime);
                    bencher.iter(|| reference_5fe76ac8330a3f65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BFD1DEDE9840739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bfd1dede9840739(regime);
                    bencher.iter(|| rust_6bfd1dede9840739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BFD1DEDE9840739.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bfd1dede9840739(regime);
                    bencher.iter(|| reference_6bfd1dede9840739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F81984EF712128E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f81984ef712128e(regime);
                    bencher.iter(|| rust_6f81984ef712128e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F81984EF712128E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f81984ef712128e(regime);
                    bencher.iter(|| reference_6f81984ef712128e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0072AE2EBA635446 , REFERENCE_0072AE2EBA635446 , RUST_00803019137541F1 , REFERENCE_00803019137541F1 , RUST_0D29DC2A4C7040E6 , REFERENCE_0D29DC2A4C7040E6 , RUST_1056C70CBD4C48E9 , REFERENCE_1056C70CBD4C48E9 , RUST_10E73A5F3E5C1732 , REFERENCE_10E73A5F3E5C1732 , RUST_1137C0663CCCDCFF , REFERENCE_1137C0663CCCDCFF , RUST_11A9A2C4DFACC7F0 , REFERENCE_11A9A2C4DFACC7F0 , RUST_1A032D6641D1AA46 , REFERENCE_1A032D6641D1AA46 , RUST_1F074865B3B92455 , REFERENCE_1F074865B3B92455 , RUST_2475B193A20B7C81 , REFERENCE_2475B193A20B7C81 , RUST_295B41FAF917E273 , REFERENCE_295B41FAF917E273 , RUST_2AB7825E2AAAF5CE , REFERENCE_2AB7825E2AAAF5CE , RUST_2E28102DE556A280 , REFERENCE_2E28102DE556A280 , RUST_2FF42A0AF396F4C8 , REFERENCE_2FF42A0AF396F4C8 , RUST_31589665BE60C430 , REFERENCE_31589665BE60C430 , RUST_33DAFE9854FDE518 , REFERENCE_33DAFE9854FDE518 , RUST_35C669BC31F69D65 , REFERENCE_35C669BC31F69D65 , RUST_39F3BE452180D138 , REFERENCE_39F3BE452180D138 , RUST_3AC68D272DD2E802 , REFERENCE_3AC68D272DD2E802 , RUST_43DD6D677B60CAC5 , REFERENCE_43DD6D677B60CAC5 , RUST_47E236A4322A88A9 , REFERENCE_47E236A4322A88A9 , RUST_4AF65165CCC8A96B , REFERENCE_4AF65165CCC8A96B , RUST_4B4986806FC02B1C , REFERENCE_4B4986806FC02B1C , RUST_4C7CEDE1488D30F2 , REFERENCE_4C7CEDE1488D30F2 , RUST_5037143A14163F5E , REFERENCE_5037143A14163F5E , RUST_50F75A29D9BA1D67 , REFERENCE_50F75A29D9BA1D67 , RUST_53953A65D1A75B7B , REFERENCE_53953A65D1A75B7B , RUST_54AAAA5958AFF323 , REFERENCE_54AAAA5958AFF323 , RUST_5FE28B02FC864534 , REFERENCE_5FE28B02FC864534 , RUST_5FE76AC8330A3F65 , REFERENCE_5FE76AC8330A3F65 , RUST_6BFD1DEDE9840739 , REFERENCE_6BFD1DEDE9840739 , RUST_6F81984EF712128E , REFERENCE_6F81984EF712128E] , } , } ,);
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
