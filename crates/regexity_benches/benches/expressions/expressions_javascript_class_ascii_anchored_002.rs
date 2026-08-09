//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_anchored_002";
regexity::regex!(Native0, "^~[/\\\\]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^~[/\\\\]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^calle[er]$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^calle[er]$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^h[1-6]$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^h[1-6]$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^file:\\/\\/\\/[a-zA-Z]:\\/", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^file:\\/\\/\\/[a-zA-Z]:\\/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\B([A-Z])", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\B([A-Z])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[a-z]$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[a-z]$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\n ]$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\n ]$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[?&]$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[?&]$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[. ]$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[. ]$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[/\\\\]$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[/\\\\]$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\\\/]$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\\\/]$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[?&]transform-only\\b", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[?&]transform-only\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[?&]html-proxy\\b", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[?&]html-proxy\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[?&]no-inline\\b", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[?&]no-inline\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[?&]inline\\b", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[?&]inline\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[?&]direct\\b", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[?&]direct\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?:\\?|&)inline\\b", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?:\\?|&)inline\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[?&]style-attr\\b", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[?&]style-attr\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[?&]url\\b", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[?&]url\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[?&]raw\\b", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[?&]raw\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[?&]inline-css\\b", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[?&]inline-css\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "addEventListener\\(['\"`]$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "addEventListener\\(['\"`]$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\.[mc][jt]s$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\.[mc][jt]s$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\.m[jt]s$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\.m[jt]s$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\.[jt]sx$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\.[jt]sx$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.c[jt]s$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.c[jt]s$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\.(?:j|t)sx\\b", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\.(?:j|t)sx\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
static ENTRIES: [support::Entry; 27usize] = [
    support::Entry {
        local: 0usize,
        index: 12971usize,
        id: "e89e97cbde05769e",
        pattern: "^~[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/env.ts",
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
        index: 12417usize,
        id: "94925baa2a9b8c33",
        pattern: "^calle[er]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-caller.js",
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
        index: 12559usize,
        id: "b7a350e96263fcad",
        pattern: "^h[1-6]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 12514usize,
        id: "12754da8595b11cd",
        pattern: "^file:\\/\\/\\/[a-zA-Z]:\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 7271usize,
        id: "cf606a7e360d1ba8",
        pattern: "\\B([A-Z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/general.ts",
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
        index: 6196usize,
        id: "0079b32eba697b73",
        pattern: "[a-z]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/estree.js",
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
        index: 5681usize,
        id: "0c011530123d3195",
        pattern: "[\\n ]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 5552usize,
        id: "0f1731faea22d5a2",
        pattern: "[?&]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 5450usize,
        id: "a2e2247814d5b9bd",
        pattern: "[. ]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/pack-app/packApp.ts",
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
        index: 5473usize,
        id: "eeb68c627480e6d6",
        pattern: "[/\\\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/MultiCompiler.js",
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
        index: 5659usize,
        id: "f5ec72c4cf776886",
        pattern: "[\\\\/]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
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
        index: 5567usize,
        id: "07a6740e4bccf819",
        pattern: "[?&]transform-only\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 5560usize,
        id: "3abce331fc171cc8",
        pattern: "[?&]html-proxy\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 5564usize,
        id: "4066637eaccbd56f",
        pattern: "[?&]no-inline\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 5563usize,
        id: "4291fa1f31ba2df1",
        pattern: "[?&]inline\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 5558usize,
        id: "496db5d356587b2d",
        pattern: "[?&]direct\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 983usize,
        id: "4a7a73cdba9005eb",
        pattern: "(?:\\?|&)inline\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro-server/util.ts",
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
        index: 5566usize,
        id: "84e0181ae4625553",
        pattern: "[?&]style-attr\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 5568usize,
        id: "e9b67675d4656fa5",
        pattern: "[?&]url\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/transform.ts",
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
        index: 5565usize,
        id: "f44988fc850310f6",
        pattern: "[?&]raw\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/transform.ts",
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
        index: 5562usize,
        id: "fbcfcf9c3069052b",
        pattern: "[?&]inline-css\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 13052usize,
        id: "eb18c482a6b67011",
        pattern: "addEventListener\\(['\"`]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 6696usize,
        id: "fbea3a2d22e9e962",
        pattern: "\\.[mc][jt]s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 6745usize,
        id: "08378151bf8a7bab",
        pattern: "\\.m[jt]s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 6693usize,
        id: "2fcc6ff6b7ca1586",
        pattern: "\\.[jt]sx$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 6712usize,
        id: "b5b8dc89653fc2fd",
        pattern: "\\.c[jt]s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 6612usize,
        id: "d582b4cc9a44dcb8",
        pattern: "\\.(?:j|t)sx\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/esbuild.ts",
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
];
mod measurements {
    use super::*;
    fn setup_rust_e89e97cbde05769e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E89E97CBDE05769E,
        GROUP_NAME,
        "count_rust_pattern_e89e97cbde05769e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e89e97cbde05769e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e89e97cbde05769e)]
    fn rust_e89e97cbde05769e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e89e97cbde05769e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e89e97cbde05769e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E89E97CBDE05769E,
        GROUP_NAME,
        "count_rust_pattern_e89e97cbde05769e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e89e97cbde05769e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e89e97cbde05769e)]
    fn reference_e89e97cbde05769e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e89e97cbde05769e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94925baa2a9b8c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94925BAA2A9B8C33,
        GROUP_NAME,
        "count_rust_calle_er_94925baa2a9b8c33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94925baa2a9b8c33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94925baa2a9b8c33)]
    fn rust_94925baa2a9b8c33(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94925baa2a9b8c33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94925baa2a9b8c33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94925BAA2A9B8C33,
        GROUP_NAME,
        "count_rust_calle_er_94925baa2a9b8c33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94925baa2a9b8c33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94925baa2a9b8c33)]
    fn reference_94925baa2a9b8c33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94925baa2a9b8c33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7a350e96263fcad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B7A350E96263FCAD, GROUP_NAME, "count_rust_h_1_6_b7a350e96263fcad")]
    #[bench::empty(args = (0usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7a350e96263fcad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7a350e96263fcad)]
    fn rust_b7a350e96263fcad(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7a350e96263fcad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7a350e96263fcad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7A350E96263FCAD,
        GROUP_NAME,
        "count_rust_h_1_6_b7a350e96263fcad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7a350e96263fcad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7a350e96263fcad)]
    fn reference_b7a350e96263fcad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7a350e96263fcad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12754da8595b11cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12754DA8595B11CD,
        GROUP_NAME,
        "count_rust_file_a_za_z_12754da8595b11cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12754da8595b11cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12754da8595b11cd)]
    fn rust_12754da8595b11cd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12754da8595b11cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12754da8595b11cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12754DA8595B11CD,
        GROUP_NAME,
        "count_rust_file_a_za_z_12754da8595b11cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12754da8595b11cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12754da8595b11cd)]
    fn reference_12754da8595b11cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12754da8595b11cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf606a7e360d1ba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF606A7E360D1BA8,
        GROUP_NAME,
        "count_javascript_b_a_z_cf606a7e360d1ba8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf606a7e360d1ba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf606a7e360d1ba8)]
    fn native_cf606a7e360d1ba8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf606a7e360d1ba8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf606a7e360d1ba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF606A7E360D1BA8, GROUP_NAME, "count_rust_b_a_z_cf606a7e360d1ba8")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf606a7e360d1ba8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf606a7e360d1ba8)]
    fn rust_cf606a7e360d1ba8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf606a7e360d1ba8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf606a7e360d1ba8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF606A7E360D1BA8,
        GROUP_NAME,
        "count_rust_b_a_z_cf606a7e360d1ba8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf606a7e360d1ba8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf606a7e360d1ba8)]
    fn reference_cf606a7e360d1ba8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf606a7e360d1ba8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0079b32eba697b73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0079B32EBA697B73, GROUP_NAME, "count_rust_a_z_0079b32eba697b73")]
    #[bench::empty(args = (0usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0079b32eba697b73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0079b32eba697b73)]
    fn rust_0079b32eba697b73(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0079b32eba697b73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0079b32eba697b73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0079B32EBA697B73,
        GROUP_NAME,
        "count_rust_a_z_0079b32eba697b73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0079b32eba697b73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0079b32eba697b73)]
    fn reference_0079b32eba697b73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0079b32eba697b73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c011530123d3195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0C011530123D3195, GROUP_NAME, "count_rust_n_0c011530123d3195")]
    #[bench::empty(args = (0usize), setup = setup_rust_0c011530123d3195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c011530123d3195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c011530123d3195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c011530123d3195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c011530123d3195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c011530123d3195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c011530123d3195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c011530123d3195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c011530123d3195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c011530123d3195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c011530123d3195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c011530123d3195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c011530123d3195)]
    fn rust_0c011530123d3195(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c011530123d3195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c011530123d3195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C011530123D3195,
        GROUP_NAME,
        "count_rust_n_0c011530123d3195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c011530123d3195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c011530123d3195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c011530123d3195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c011530123d3195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c011530123d3195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c011530123d3195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c011530123d3195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c011530123d3195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c011530123d3195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c011530123d3195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c011530123d3195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c011530123d3195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c011530123d3195)]
    fn reference_0c011530123d3195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c011530123d3195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f1731faea22d5a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F1731FAEA22D5A2,
        GROUP_NAME,
        "count_rust_pattern_0f1731faea22d5a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f1731faea22d5a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f1731faea22d5a2)]
    fn rust_0f1731faea22d5a2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f1731faea22d5a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f1731faea22d5a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F1731FAEA22D5A2,
        GROUP_NAME,
        "count_rust_pattern_0f1731faea22d5a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f1731faea22d5a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f1731faea22d5a2)]
    fn reference_0f1731faea22d5a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f1731faea22d5a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2e2247814d5b9bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2E2247814D5B9BD,
        GROUP_NAME,
        "count_rust_pattern_a2e2247814d5b9bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2e2247814d5b9bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2e2247814d5b9bd)]
    fn rust_a2e2247814d5b9bd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2e2247814d5b9bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2e2247814d5b9bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2E2247814D5B9BD,
        GROUP_NAME,
        "count_rust_pattern_a2e2247814d5b9bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2e2247814d5b9bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2e2247814d5b9bd)]
    fn reference_a2e2247814d5b9bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2e2247814d5b9bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eeb68c627480e6d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEB68C627480E6D6,
        GROUP_NAME,
        "count_rust_pattern_eeb68c627480e6d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eeb68c627480e6d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eeb68c627480e6d6)]
    fn rust_eeb68c627480e6d6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eeb68c627480e6d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eeb68c627480e6d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEB68C627480E6D6,
        GROUP_NAME,
        "count_rust_pattern_eeb68c627480e6d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eeb68c627480e6d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eeb68c627480e6d6)]
    fn reference_eeb68c627480e6d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eeb68c627480e6d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5ec72c4cf776886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5EC72C4CF776886,
        GROUP_NAME,
        "count_rust_pattern_f5ec72c4cf776886"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5ec72c4cf776886)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5ec72c4cf776886)]
    fn rust_f5ec72c4cf776886(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5ec72c4cf776886"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5ec72c4cf776886(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5EC72C4CF776886,
        GROUP_NAME,
        "count_rust_pattern_f5ec72c4cf776886"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5ec72c4cf776886)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5ec72c4cf776886)]
    fn reference_f5ec72c4cf776886(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5ec72c4cf776886"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07a6740e4bccf819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07A6740E4BCCF819,
        GROUP_NAME,
        "count_javascript_transform_only_b_07a6740e4bccf819"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::space_run(args = (8usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::alternating(args = (10usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07a6740e4bccf819)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07a6740e4bccf819)]
    fn native_07a6740e4bccf819(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07a6740e4bccf819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07a6740e4bccf819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07A6740E4BCCF819,
        GROUP_NAME,
        "count_rust_transform_only_b_07a6740e4bccf819"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07a6740e4bccf819)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07a6740e4bccf819)]
    fn rust_07a6740e4bccf819(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07a6740e4bccf819"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07a6740e4bccf819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07A6740E4BCCF819,
        GROUP_NAME,
        "count_rust_transform_only_b_07a6740e4bccf819"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07a6740e4bccf819)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07a6740e4bccf819)]
    fn reference_07a6740e4bccf819(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07a6740e4bccf819"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3abce331fc171cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ABCE331FC171CC8,
        GROUP_NAME,
        "count_javascript_html_proxy_b_3abce331fc171cc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3abce331fc171cc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3abce331fc171cc8)]
    fn native_3abce331fc171cc8(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3abce331fc171cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3abce331fc171cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3ABCE331FC171CC8,
        GROUP_NAME,
        "count_rust_html_proxy_b_3abce331fc171cc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3abce331fc171cc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3abce331fc171cc8)]
    fn rust_3abce331fc171cc8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3abce331fc171cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3abce331fc171cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ABCE331FC171CC8,
        GROUP_NAME,
        "count_rust_html_proxy_b_3abce331fc171cc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3abce331fc171cc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3abce331fc171cc8)]
    fn reference_3abce331fc171cc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3abce331fc171cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4066637eaccbd56f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4066637EACCBD56F,
        GROUP_NAME,
        "count_javascript_no_inline_b_4066637eaccbd56f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4066637eaccbd56f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4066637eaccbd56f)]
    fn native_4066637eaccbd56f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4066637eaccbd56f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4066637eaccbd56f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4066637EACCBD56F,
        GROUP_NAME,
        "count_rust_no_inline_b_4066637eaccbd56f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4066637eaccbd56f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4066637eaccbd56f)]
    fn rust_4066637eaccbd56f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4066637eaccbd56f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4066637eaccbd56f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4066637EACCBD56F,
        GROUP_NAME,
        "count_rust_no_inline_b_4066637eaccbd56f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4066637eaccbd56f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4066637eaccbd56f)]
    fn reference_4066637eaccbd56f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4066637eaccbd56f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4291fa1f31ba2df1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4291FA1F31BA2DF1,
        GROUP_NAME,
        "count_javascript_inline_b_4291fa1f31ba2df1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4291fa1f31ba2df1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4291fa1f31ba2df1)]
    fn native_4291fa1f31ba2df1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4291fa1f31ba2df1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4291fa1f31ba2df1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4291FA1F31BA2DF1,
        GROUP_NAME,
        "count_rust_inline_b_4291fa1f31ba2df1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4291fa1f31ba2df1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4291fa1f31ba2df1)]
    fn rust_4291fa1f31ba2df1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4291fa1f31ba2df1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4291fa1f31ba2df1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4291FA1F31BA2DF1,
        GROUP_NAME,
        "count_rust_inline_b_4291fa1f31ba2df1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4291fa1f31ba2df1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4291fa1f31ba2df1)]
    fn reference_4291fa1f31ba2df1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4291fa1f31ba2df1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_496db5d356587b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_496DB5D356587B2D,
        GROUP_NAME,
        "count_javascript_direct_b_496db5d356587b2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_496db5d356587b2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_496db5d356587b2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_496db5d356587b2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_496db5d356587b2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_496db5d356587b2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_496db5d356587b2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_496db5d356587b2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_496db5d356587b2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_496db5d356587b2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_496db5d356587b2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_496db5d356587b2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_496db5d356587b2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_496db5d356587b2d)]
    fn native_496db5d356587b2d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_496db5d356587b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_496db5d356587b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_496DB5D356587B2D,
        GROUP_NAME,
        "count_rust_direct_b_496db5d356587b2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_496db5d356587b2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_496db5d356587b2d)]
    fn rust_496db5d356587b2d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_496db5d356587b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_496db5d356587b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_496DB5D356587B2D,
        GROUP_NAME,
        "count_rust_direct_b_496db5d356587b2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_496db5d356587b2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_496db5d356587b2d)]
    fn reference_496db5d356587b2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_496db5d356587b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a7a73cdba9005eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A7A73CDBA9005EB,
        GROUP_NAME,
        "count_javascript_inline_b_4a7a73cdba9005eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a7a73cdba9005eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a7a73cdba9005eb)]
    fn native_4a7a73cdba9005eb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a7a73cdba9005eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a7a73cdba9005eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A7A73CDBA9005EB,
        GROUP_NAME,
        "count_rust_inline_b_4a7a73cdba9005eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a7a73cdba9005eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a7a73cdba9005eb)]
    fn rust_4a7a73cdba9005eb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a7a73cdba9005eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a7a73cdba9005eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A7A73CDBA9005EB,
        GROUP_NAME,
        "count_rust_inline_b_4a7a73cdba9005eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a7a73cdba9005eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a7a73cdba9005eb)]
    fn reference_4a7a73cdba9005eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a7a73cdba9005eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84e0181ae4625553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84E0181AE4625553,
        GROUP_NAME,
        "count_javascript_style_attr_b_84e0181ae4625553"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84e0181ae4625553)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84e0181ae4625553)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84e0181ae4625553)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84e0181ae4625553)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84e0181ae4625553)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84e0181ae4625553)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84e0181ae4625553)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84e0181ae4625553)]
    #[bench::space_run(args = (8usize), setup = setup_native_84e0181ae4625553)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84e0181ae4625553)]
    #[bench::alternating(args = (10usize), setup = setup_native_84e0181ae4625553)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84e0181ae4625553)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84e0181ae4625553)]
    fn native_84e0181ae4625553(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84e0181ae4625553"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84e0181ae4625553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84E0181AE4625553,
        GROUP_NAME,
        "count_rust_style_attr_b_84e0181ae4625553"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84e0181ae4625553)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84e0181ae4625553)]
    fn rust_84e0181ae4625553(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84e0181ae4625553"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84e0181ae4625553(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84E0181AE4625553,
        GROUP_NAME,
        "count_rust_style_attr_b_84e0181ae4625553"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84e0181ae4625553)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84e0181ae4625553)]
    fn reference_84e0181ae4625553(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84e0181ae4625553"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9b67675d4656fa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9B67675D4656FA5,
        GROUP_NAME,
        "count_javascript_url_b_e9b67675d4656fa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9b67675d4656fa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9b67675d4656fa5)]
    fn native_e9b67675d4656fa5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9b67675d4656fa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9b67675d4656fa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9B67675D4656FA5, GROUP_NAME, "count_rust_url_b_e9b67675d4656fa5")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9b67675d4656fa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9b67675d4656fa5)]
    fn rust_e9b67675d4656fa5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9b67675d4656fa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9b67675d4656fa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9B67675D4656FA5,
        GROUP_NAME,
        "count_rust_url_b_e9b67675d4656fa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9b67675d4656fa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9b67675d4656fa5)]
    fn reference_e9b67675d4656fa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9b67675d4656fa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f44988fc850310f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F44988FC850310F6,
        GROUP_NAME,
        "count_javascript_raw_b_f44988fc850310f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f44988fc850310f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f44988fc850310f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f44988fc850310f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f44988fc850310f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f44988fc850310f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f44988fc850310f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f44988fc850310f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f44988fc850310f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f44988fc850310f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f44988fc850310f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f44988fc850310f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f44988fc850310f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f44988fc850310f6)]
    fn native_f44988fc850310f6(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f44988fc850310f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f44988fc850310f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F44988FC850310F6, GROUP_NAME, "count_rust_raw_b_f44988fc850310f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f44988fc850310f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f44988fc850310f6)]
    fn rust_f44988fc850310f6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f44988fc850310f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f44988fc850310f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F44988FC850310F6,
        GROUP_NAME,
        "count_rust_raw_b_f44988fc850310f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f44988fc850310f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f44988fc850310f6)]
    fn reference_f44988fc850310f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f44988fc850310f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbcfcf9c3069052b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBCFCF9C3069052B,
        GROUP_NAME,
        "count_javascript_inline_css_b_fbcfcf9c3069052b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbcfcf9c3069052b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbcfcf9c3069052b)]
    fn native_fbcfcf9c3069052b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbcfcf9c3069052b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbcfcf9c3069052b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBCFCF9C3069052B,
        GROUP_NAME,
        "count_rust_inline_css_b_fbcfcf9c3069052b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbcfcf9c3069052b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbcfcf9c3069052b)]
    fn rust_fbcfcf9c3069052b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbcfcf9c3069052b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbcfcf9c3069052b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBCFCF9C3069052B,
        GROUP_NAME,
        "count_rust_inline_css_b_fbcfcf9c3069052b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbcfcf9c3069052b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbcfcf9c3069052b)]
    fn reference_fbcfcf9c3069052b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbcfcf9c3069052b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb18c482a6b67011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB18C482A6B67011,
        GROUP_NAME,
        "count_rust_addeventlistener_eb18c482a6b67011"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb18c482a6b67011)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb18c482a6b67011)]
    fn rust_eb18c482a6b67011(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb18c482a6b67011"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb18c482a6b67011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB18C482A6B67011,
        GROUP_NAME,
        "count_rust_addeventlistener_eb18c482a6b67011"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb18c482a6b67011)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb18c482a6b67011)]
    fn reference_eb18c482a6b67011(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb18c482a6b67011"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbea3a2d22e9e962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBEA3A2D22E9E962,
        GROUP_NAME,
        "count_rust_mc_jt_s_fbea3a2d22e9e962"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbea3a2d22e9e962)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbea3a2d22e9e962)]
    fn rust_fbea3a2d22e9e962(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbea3a2d22e9e962"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbea3a2d22e9e962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBEA3A2D22E9E962,
        GROUP_NAME,
        "count_rust_mc_jt_s_fbea3a2d22e9e962"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbea3a2d22e9e962)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbea3a2d22e9e962)]
    fn reference_fbea3a2d22e9e962(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbea3a2d22e9e962"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08378151bf8a7bab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08378151BF8A7BAB,
        GROUP_NAME,
        "count_rust_m_jt_s_08378151bf8a7bab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08378151bf8a7bab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08378151bf8a7bab)]
    fn rust_08378151bf8a7bab(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08378151bf8a7bab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08378151bf8a7bab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08378151BF8A7BAB,
        GROUP_NAME,
        "count_rust_m_jt_s_08378151bf8a7bab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08378151bf8a7bab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08378151bf8a7bab)]
    fn reference_08378151bf8a7bab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08378151bf8a7bab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fcc6ff6b7ca1586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2FCC6FF6B7CA1586, GROUP_NAME, "count_rust_jt_sx_2fcc6ff6b7ca1586")]
    #[bench::empty(args = (0usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fcc6ff6b7ca1586)]
    fn rust_2fcc6ff6b7ca1586(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fcc6ff6b7ca1586"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fcc6ff6b7ca1586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FCC6FF6B7CA1586,
        GROUP_NAME,
        "count_rust_jt_sx_2fcc6ff6b7ca1586"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fcc6ff6b7ca1586)]
    fn reference_2fcc6ff6b7ca1586(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fcc6ff6b7ca1586"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5b8dc89653fc2fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5B8DC89653FC2FD,
        GROUP_NAME,
        "count_rust_c_jt_s_b5b8dc89653fc2fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5b8dc89653fc2fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5b8dc89653fc2fd)]
    fn rust_b5b8dc89653fc2fd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5b8dc89653fc2fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5b8dc89653fc2fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5B8DC89653FC2FD,
        GROUP_NAME,
        "count_rust_c_jt_s_b5b8dc89653fc2fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5b8dc89653fc2fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5b8dc89653fc2fd)]
    fn reference_b5b8dc89653fc2fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5b8dc89653fc2fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d582b4cc9a44dcb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D582B4CC9A44DCB8,
        GROUP_NAME,
        "count_javascript_j_t_sx_b_d582b4cc9a44dcb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d582b4cc9a44dcb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d582b4cc9a44dcb8)]
    fn native_d582b4cc9a44dcb8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d582b4cc9a44dcb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d582b4cc9a44dcb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D582B4CC9A44DCB8,
        GROUP_NAME,
        "count_rust_j_t_sx_b_d582b4cc9a44dcb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d582b4cc9a44dcb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d582b4cc9a44dcb8)]
    fn rust_d582b4cc9a44dcb8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d582b4cc9a44dcb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d582b4cc9a44dcb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D582B4CC9A44DCB8,
        GROUP_NAME,
        "count_rust_j_t_sx_b_d582b4cc9a44dcb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d582b4cc9a44dcb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d582b4cc9a44dcb8)]
    fn reference_d582b4cc9a44dcb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d582b4cc9a44dcb8"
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
                criterion::BenchmarkId::new(RUST_E89E97CBDE05769E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e89e97cbde05769e(regime);
                    bencher.iter(|| rust_e89e97cbde05769e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E89E97CBDE05769E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e89e97cbde05769e(regime);
                    bencher.iter(|| reference_e89e97cbde05769e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94925BAA2A9B8C33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94925baa2a9b8c33(regime);
                    bencher.iter(|| rust_94925baa2a9b8c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94925BAA2A9B8C33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94925baa2a9b8c33(regime);
                    bencher.iter(|| reference_94925baa2a9b8c33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7A350E96263FCAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7a350e96263fcad(regime);
                    bencher.iter(|| rust_b7a350e96263fcad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7A350E96263FCAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7a350e96263fcad(regime);
                    bencher.iter(|| reference_b7a350e96263fcad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12754DA8595B11CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12754da8595b11cd(regime);
                    bencher.iter(|| rust_12754da8595b11cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12754DA8595B11CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12754da8595b11cd(regime);
                    bencher.iter(|| reference_12754da8595b11cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF606A7E360D1BA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf606a7e360d1ba8(regime);
                    bencher.iter(|| native_cf606a7e360d1ba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF606A7E360D1BA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf606a7e360d1ba8(regime);
                    bencher.iter(|| rust_cf606a7e360d1ba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF606A7E360D1BA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf606a7e360d1ba8(regime);
                    bencher.iter(|| reference_cf606a7e360d1ba8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0079B32EBA697B73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0079b32eba697b73(regime);
                    bencher.iter(|| rust_0079b32eba697b73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0079B32EBA697B73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0079b32eba697b73(regime);
                    bencher.iter(|| reference_0079b32eba697b73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C011530123D3195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c011530123d3195(regime);
                    bencher.iter(|| rust_0c011530123d3195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C011530123D3195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c011530123d3195(regime);
                    bencher.iter(|| reference_0c011530123d3195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F1731FAEA22D5A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f1731faea22d5a2(regime);
                    bencher.iter(|| rust_0f1731faea22d5a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F1731FAEA22D5A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f1731faea22d5a2(regime);
                    bencher.iter(|| reference_0f1731faea22d5a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2E2247814D5B9BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2e2247814d5b9bd(regime);
                    bencher.iter(|| rust_a2e2247814d5b9bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2E2247814D5B9BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2e2247814d5b9bd(regime);
                    bencher.iter(|| reference_a2e2247814d5b9bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEB68C627480E6D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eeb68c627480e6d6(regime);
                    bencher.iter(|| rust_eeb68c627480e6d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEB68C627480E6D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eeb68c627480e6d6(regime);
                    bencher.iter(|| reference_eeb68c627480e6d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5EC72C4CF776886.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5ec72c4cf776886(regime);
                    bencher.iter(|| rust_f5ec72c4cf776886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5EC72C4CF776886.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5ec72c4cf776886(regime);
                    bencher.iter(|| reference_f5ec72c4cf776886(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07A6740E4BCCF819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07a6740e4bccf819(regime);
                    bencher.iter(|| native_07a6740e4bccf819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07A6740E4BCCF819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07a6740e4bccf819(regime);
                    bencher.iter(|| rust_07a6740e4bccf819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07A6740E4BCCF819.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07a6740e4bccf819(regime);
                    bencher.iter(|| reference_07a6740e4bccf819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ABCE331FC171CC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3abce331fc171cc8(regime);
                    bencher.iter(|| native_3abce331fc171cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3ABCE331FC171CC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3abce331fc171cc8(regime);
                    bencher.iter(|| rust_3abce331fc171cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ABCE331FC171CC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3abce331fc171cc8(regime);
                    bencher.iter(|| reference_3abce331fc171cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4066637EACCBD56F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4066637eaccbd56f(regime);
                    bencher.iter(|| native_4066637eaccbd56f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4066637EACCBD56F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4066637eaccbd56f(regime);
                    bencher.iter(|| rust_4066637eaccbd56f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4066637EACCBD56F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4066637eaccbd56f(regime);
                    bencher.iter(|| reference_4066637eaccbd56f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4291FA1F31BA2DF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4291fa1f31ba2df1(regime);
                    bencher.iter(|| native_4291fa1f31ba2df1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4291FA1F31BA2DF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4291fa1f31ba2df1(regime);
                    bencher.iter(|| rust_4291fa1f31ba2df1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4291FA1F31BA2DF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4291fa1f31ba2df1(regime);
                    bencher.iter(|| reference_4291fa1f31ba2df1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_496DB5D356587B2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_496db5d356587b2d(regime);
                    bencher.iter(|| native_496db5d356587b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_496DB5D356587B2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_496db5d356587b2d(regime);
                    bencher.iter(|| rust_496db5d356587b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_496DB5D356587B2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_496db5d356587b2d(regime);
                    bencher.iter(|| reference_496db5d356587b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A7A73CDBA9005EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a7a73cdba9005eb(regime);
                    bencher.iter(|| native_4a7a73cdba9005eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A7A73CDBA9005EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a7a73cdba9005eb(regime);
                    bencher.iter(|| rust_4a7a73cdba9005eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A7A73CDBA9005EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a7a73cdba9005eb(regime);
                    bencher.iter(|| reference_4a7a73cdba9005eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84E0181AE4625553.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84e0181ae4625553(regime);
                    bencher.iter(|| native_84e0181ae4625553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84E0181AE4625553.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84e0181ae4625553(regime);
                    bencher.iter(|| rust_84e0181ae4625553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84E0181AE4625553.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84e0181ae4625553(regime);
                    bencher.iter(|| reference_84e0181ae4625553(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9B67675D4656FA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9b67675d4656fa5(regime);
                    bencher.iter(|| native_e9b67675d4656fa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9B67675D4656FA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9b67675d4656fa5(regime);
                    bencher.iter(|| rust_e9b67675d4656fa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9B67675D4656FA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9b67675d4656fa5(regime);
                    bencher.iter(|| reference_e9b67675d4656fa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F44988FC850310F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f44988fc850310f6(regime);
                    bencher.iter(|| native_f44988fc850310f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F44988FC850310F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f44988fc850310f6(regime);
                    bencher.iter(|| rust_f44988fc850310f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F44988FC850310F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f44988fc850310f6(regime);
                    bencher.iter(|| reference_f44988fc850310f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBCFCF9C3069052B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbcfcf9c3069052b(regime);
                    bencher.iter(|| native_fbcfcf9c3069052b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBCFCF9C3069052B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbcfcf9c3069052b(regime);
                    bencher.iter(|| rust_fbcfcf9c3069052b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBCFCF9C3069052B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbcfcf9c3069052b(regime);
                    bencher.iter(|| reference_fbcfcf9c3069052b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB18C482A6B67011.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb18c482a6b67011(regime);
                    bencher.iter(|| rust_eb18c482a6b67011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB18C482A6B67011.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb18c482a6b67011(regime);
                    bencher.iter(|| reference_eb18c482a6b67011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBEA3A2D22E9E962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbea3a2d22e9e962(regime);
                    bencher.iter(|| rust_fbea3a2d22e9e962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBEA3A2D22E9E962.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbea3a2d22e9e962(regime);
                    bencher.iter(|| reference_fbea3a2d22e9e962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08378151BF8A7BAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08378151bf8a7bab(regime);
                    bencher.iter(|| rust_08378151bf8a7bab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08378151BF8A7BAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08378151bf8a7bab(regime);
                    bencher.iter(|| reference_08378151bf8a7bab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FCC6FF6B7CA1586.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fcc6ff6b7ca1586(regime);
                    bencher.iter(|| rust_2fcc6ff6b7ca1586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FCC6FF6B7CA1586.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fcc6ff6b7ca1586(regime);
                    bencher.iter(|| reference_2fcc6ff6b7ca1586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5B8DC89653FC2FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5b8dc89653fc2fd(regime);
                    bencher.iter(|| rust_b5b8dc89653fc2fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5B8DC89653FC2FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5b8dc89653fc2fd(regime);
                    bencher.iter(|| reference_b5b8dc89653fc2fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D582B4CC9A44DCB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d582b4cc9a44dcb8(regime);
                    bencher.iter(|| native_d582b4cc9a44dcb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D582B4CC9A44DCB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d582b4cc9a44dcb8(regime);
                    bencher.iter(|| rust_d582b4cc9a44dcb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D582B4CC9A44DCB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d582b4cc9a44dcb8(regime);
                    bencher.iter(|| reference_d582b4cc9a44dcb8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E89E97CBDE05769E , REFERENCE_E89E97CBDE05769E , RUST_94925BAA2A9B8C33 , REFERENCE_94925BAA2A9B8C33 , RUST_B7A350E96263FCAD , REFERENCE_B7A350E96263FCAD , RUST_12754DA8595B11CD , REFERENCE_12754DA8595B11CD , NATIVE_CF606A7E360D1BA8 , RUST_CF606A7E360D1BA8 , REFERENCE_CF606A7E360D1BA8 , RUST_0079B32EBA697B73 , REFERENCE_0079B32EBA697B73 , RUST_0C011530123D3195 , REFERENCE_0C011530123D3195 , RUST_0F1731FAEA22D5A2 , REFERENCE_0F1731FAEA22D5A2 , RUST_A2E2247814D5B9BD , REFERENCE_A2E2247814D5B9BD , RUST_EEB68C627480E6D6 , REFERENCE_EEB68C627480E6D6 , RUST_F5EC72C4CF776886 , REFERENCE_F5EC72C4CF776886 , NATIVE_07A6740E4BCCF819 , RUST_07A6740E4BCCF819 , REFERENCE_07A6740E4BCCF819 , NATIVE_3ABCE331FC171CC8 , RUST_3ABCE331FC171CC8 , REFERENCE_3ABCE331FC171CC8 , NATIVE_4066637EACCBD56F , RUST_4066637EACCBD56F , REFERENCE_4066637EACCBD56F , NATIVE_4291FA1F31BA2DF1 , RUST_4291FA1F31BA2DF1 , REFERENCE_4291FA1F31BA2DF1 , NATIVE_496DB5D356587B2D , RUST_496DB5D356587B2D , REFERENCE_496DB5D356587B2D , NATIVE_4A7A73CDBA9005EB , RUST_4A7A73CDBA9005EB , REFERENCE_4A7A73CDBA9005EB , NATIVE_84E0181AE4625553 , RUST_84E0181AE4625553 , REFERENCE_84E0181AE4625553 , NATIVE_E9B67675D4656FA5 , RUST_E9B67675D4656FA5 , REFERENCE_E9B67675D4656FA5 , NATIVE_F44988FC850310F6 , RUST_F44988FC850310F6 , REFERENCE_F44988FC850310F6 , NATIVE_FBCFCF9C3069052B , RUST_FBCFCF9C3069052B , REFERENCE_FBCFCF9C3069052B , RUST_EB18C482A6B67011 , REFERENCE_EB18C482A6B67011 , RUST_FBEA3A2D22E9E962 , REFERENCE_FBEA3A2D22E9E962 , RUST_08378151BF8A7BAB , REFERENCE_08378151BF8A7BAB , RUST_2FCC6FF6B7CA1586 , REFERENCE_2FCC6FF6B7CA1586 , RUST_B5B8DC89653FC2FD , REFERENCE_B5B8DC89653FC2FD , NATIVE_D582B4CC9A44DCB8 , RUST_D582B4CC9A44DCB8 , REFERENCE_D582B4CC9A44DCB8] , } , } ,);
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
