//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_000";
regexity::regex!(Native0, "^package\\/", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^package\\/", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^win", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^win", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^__vite-", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^__vite-", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^socks5:\\/\\/", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^socks5:\\/\\/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^ ", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^ ", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^#", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^#", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\"", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\"", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^'", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^'", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^&", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^&", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^-", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^-", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^@", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^@", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^_", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^_", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^r", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^r", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^v", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^v", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^~", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^~", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^Revert \"", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^Revert \"", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^panic:", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^panic:", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^Update REVISION", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^Update REVISION", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^#types\\/", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^#types\\/", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^Update github\\/codeql-action",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^Update github\\/codeql-action", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^npm-debug\\.log", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^npm-debug\\.log", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^data-v-", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^data-v-", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^https", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^https", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^data:", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^data:", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^-ms-", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^-ms-", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^>\\n", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^>\\n", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\.@", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\.@", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^## ", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^## ", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^otpauth:[/][/]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^otpauth:[/][/]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^git\\+", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^git\\+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^rolldown\\/", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^rolldown\\/", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^_ctx\\.", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^_ctx\\.", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12777usize,
        id: "022d49446ac4bc82",
        pattern: "^package\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/tar.js",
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
        index: 12951usize,
        id: "02353c4ed311de0d",
        pattern: "^win",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/workers/src/process/ProcessWorker.js",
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
        index: 12358usize,
        id: "039d32e4c7e4260c",
        pattern: "^__vite-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/resolve.ts",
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
        index: 12850usize,
        id: "07c62839f8972a89",
        pattern: "^socks5:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/webkit/webkit.ts",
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
        index: 8574usize,
        id: "0956ec07b5e3f613",
        pattern: "^ ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 8633usize,
        id: "0956ed07b5e3f7c6",
        pattern: "^#",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/utils/src/is-url.js",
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
        index: 8611usize,
        id: "0956ee07b5e3f979",
        pattern: "^\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 8716usize,
        id: "0956f107b5e3fe92",
        pattern: "^'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/scripts/cmd/build.js",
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
        index: 8712usize,
        id: "0956f207b5e40045",
        pattern: "^&",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 10290usize,
        id: "0956f707b5e408c4",
        pattern: "^-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 10629usize,
        id: "09570c07b5e42c73",
        pattern: "^@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/pack.js",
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
        index: 12341usize,
        id: "09572907b5e45dba",
        pattern: "^_",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 12808usize,
        id: "09573e07b5e48169",
        pattern: "^r",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/bisect-chromium.mjs",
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
        index: 12909usize,
        id: "09574207b5e48835",
        pattern: "^v",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/gulpfile.js",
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
        index: 12967usize,
        id: "09574a07b5e495cd",
        pattern: "^~",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/check.ts",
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
        index: 10838usize,
        id: "0a3eba78437b540d",
        pattern: "^Revert \"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12780usize,
        id: "0ed863ca497da04e",
        pattern: "^panic:",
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
        index: 10876usize,
        id: "1212268305629c15",
        pattern: "^Update REVISION",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 8698usize,
        id: "131d0ee874ff46e2",
        pattern: "^#types\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 10882usize,
        id: "14442e86323bec07",
        pattern: "^Update github\\/codeql-action",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12744usize,
        id: "15c1a5199b79bf28",
        pattern: "^npm-debug\\.log",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/shared.ts",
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
        index: 12439usize,
        id: "178d1b02d1eb8d91",
        pattern: "^data-v-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/compileScript.ts",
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
        index: 12599usize,
        id: "1862f1e0413280e6",
        pattern: "^https",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/sw/main.ts",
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
        index: 12440usize,
        id: "1b1a95c8a4d99431",
        pattern: "^data:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/extras/ImageUtils.js",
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
        index: 10367usize,
        id: "1d50978534ea965f",
        pattern: "^-ms-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/css/cssCamelCase.js",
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
        index: 10625usize,
        id: "254e4d4dc4cfb857",
        pattern: "^>\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/process-messages/index.js",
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
        index: 11781usize,
        id: "28b7414e579d8a51",
        pattern: "^\\.@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/dist-tag.js",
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
        index: 8658usize,
        id: "299d964d361cf90d",
        pattern: "^## ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/checkChangelog.mjs",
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
        index: 12770usize,
        id: "2b8ae7b82ac54960",
        pattern: "^otpauth:[/][/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/profile.js",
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
        index: 12544usize,
        id: "2cda3e19903ba1c6",
        pattern: "^git\\+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/package-url-cmd.js",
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
        index: 12835usize,
        id: "2f4da19635d51607",
        pattern: "^rolldown\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
        index: 12360usize,
        id: "326c01d8b4fd8d95",
        pattern: "^_ctx\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/codegen.ts",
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
    fn setup_rust_022d49446ac4bc82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_022D49446AC4BC82,
        GROUP_NAME,
        "count_rust_package_022d49446ac4bc82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_022d49446ac4bc82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_022d49446ac4bc82)]
    fn rust_022d49446ac4bc82(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_022d49446ac4bc82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_022d49446ac4bc82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_022D49446AC4BC82,
        GROUP_NAME,
        "count_rust_package_022d49446ac4bc82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_022d49446ac4bc82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_022d49446ac4bc82)]
    fn reference_022d49446ac4bc82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_022d49446ac4bc82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02353c4ed311de0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_02353C4ED311DE0D, GROUP_NAME, "count_rust_win_02353c4ed311de0d")]
    #[bench::empty(args = (0usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02353c4ed311de0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02353c4ed311de0d)]
    fn rust_02353c4ed311de0d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02353c4ed311de0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02353c4ed311de0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02353C4ED311DE0D,
        GROUP_NAME,
        "count_rust_win_02353c4ed311de0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02353c4ed311de0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02353c4ed311de0d)]
    fn reference_02353c4ed311de0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02353c4ed311de0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_039d32e4c7e4260c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_039D32E4C7E4260C, GROUP_NAME, "count_rust_vite_039d32e4c7e4260c")]
    #[bench::empty(args = (0usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_039d32e4c7e4260c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_039d32e4c7e4260c)]
    fn rust_039d32e4c7e4260c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_039d32e4c7e4260c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_039d32e4c7e4260c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_039D32E4C7E4260C,
        GROUP_NAME,
        "count_rust_vite_039d32e4c7e4260c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_039d32e4c7e4260c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_039d32e4c7e4260c)]
    fn reference_039d32e4c7e4260c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_039d32e4c7e4260c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07c62839f8972a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07C62839F8972A89,
        GROUP_NAME,
        "count_rust_socks5_07c62839f8972a89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07c62839f8972a89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07c62839f8972a89)]
    fn rust_07c62839f8972a89(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07c62839f8972a89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07c62839f8972a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07C62839F8972A89,
        GROUP_NAME,
        "count_rust_socks5_07c62839f8972a89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07c62839f8972a89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07c62839f8972a89)]
    fn reference_07c62839f8972a89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07c62839f8972a89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956ec07b5e3f613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956EC07B5E3F613,
        GROUP_NAME,
        "count_rust_pattern_0956ec07b5e3f613"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956ec07b5e3f613)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956ec07b5e3f613)]
    fn rust_0956ec07b5e3f613(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956ec07b5e3f613"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956ec07b5e3f613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956EC07B5E3F613,
        GROUP_NAME,
        "count_rust_pattern_0956ec07b5e3f613"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956ec07b5e3f613)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956ec07b5e3f613)]
    fn reference_0956ec07b5e3f613(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956ec07b5e3f613"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956ed07b5e3f7c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956ED07B5E3F7C6,
        GROUP_NAME,
        "count_rust_pattern_0956ed07b5e3f7c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956ed07b5e3f7c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956ed07b5e3f7c6)]
    fn rust_0956ed07b5e3f7c6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956ed07b5e3f7c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956ed07b5e3f7c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956ED07B5E3F7C6,
        GROUP_NAME,
        "count_rust_pattern_0956ed07b5e3f7c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956ed07b5e3f7c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956ed07b5e3f7c6)]
    fn reference_0956ed07b5e3f7c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956ed07b5e3f7c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956ee07b5e3f979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956EE07B5E3F979,
        GROUP_NAME,
        "count_rust_pattern_0956ee07b5e3f979"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956ee07b5e3f979)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956ee07b5e3f979)]
    fn rust_0956ee07b5e3f979(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956ee07b5e3f979"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956ee07b5e3f979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956EE07B5E3F979,
        GROUP_NAME,
        "count_rust_pattern_0956ee07b5e3f979"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956ee07b5e3f979)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956ee07b5e3f979)]
    fn reference_0956ee07b5e3f979(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956ee07b5e3f979"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956f107b5e3fe92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956F107B5E3FE92,
        GROUP_NAME,
        "count_rust_pattern_0956f107b5e3fe92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956f107b5e3fe92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956f107b5e3fe92)]
    fn rust_0956f107b5e3fe92(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956f107b5e3fe92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956f107b5e3fe92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956F107B5E3FE92,
        GROUP_NAME,
        "count_rust_pattern_0956f107b5e3fe92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956f107b5e3fe92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956f107b5e3fe92)]
    fn reference_0956f107b5e3fe92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956f107b5e3fe92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956f207b5e40045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956F207B5E40045,
        GROUP_NAME,
        "count_rust_pattern_0956f207b5e40045"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956f207b5e40045)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956f207b5e40045)]
    fn rust_0956f207b5e40045(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956f207b5e40045"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956f207b5e40045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956F207B5E40045,
        GROUP_NAME,
        "count_rust_pattern_0956f207b5e40045"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956f207b5e40045)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956f207b5e40045)]
    fn reference_0956f207b5e40045(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956f207b5e40045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0956f707b5e408c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0956F707B5E408C4,
        GROUP_NAME,
        "count_rust_pattern_0956f707b5e408c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0956f707b5e408c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0956f707b5e408c4)]
    fn rust_0956f707b5e408c4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0956f707b5e408c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956f707b5e408c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956F707B5E408C4,
        GROUP_NAME,
        "count_rust_pattern_0956f707b5e408c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956f707b5e408c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956f707b5e408c4)]
    fn reference_0956f707b5e408c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956f707b5e408c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09570c07b5e42c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09570C07B5E42C73,
        GROUP_NAME,
        "count_rust_pattern_09570c07b5e42c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09570c07b5e42c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09570c07b5e42c73)]
    fn rust_09570c07b5e42c73(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09570c07b5e42c73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09570c07b5e42c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09570C07B5E42C73,
        GROUP_NAME,
        "count_rust_pattern_09570c07b5e42c73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09570c07b5e42c73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09570c07b5e42c73)]
    fn reference_09570c07b5e42c73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09570c07b5e42c73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09572907b5e45dba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09572907B5E45DBA,
        GROUP_NAME,
        "count_rust_pattern_09572907b5e45dba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09572907b5e45dba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09572907b5e45dba)]
    fn rust_09572907b5e45dba(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09572907b5e45dba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09572907b5e45dba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09572907B5E45DBA,
        GROUP_NAME,
        "count_rust_pattern_09572907b5e45dba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09572907b5e45dba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09572907b5e45dba)]
    fn reference_09572907b5e45dba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09572907b5e45dba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09573e07b5e48169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09573E07B5E48169, GROUP_NAME, "count_rust_r_09573e07b5e48169")]
    #[bench::empty(args = (0usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09573e07b5e48169)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09573e07b5e48169)]
    fn rust_09573e07b5e48169(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09573e07b5e48169"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09573e07b5e48169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09573E07B5E48169,
        GROUP_NAME,
        "count_rust_r_09573e07b5e48169"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09573e07b5e48169)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09573e07b5e48169)]
    fn reference_09573e07b5e48169(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09573e07b5e48169"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09574207b5e48835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09574207B5E48835, GROUP_NAME, "count_rust_v_09574207b5e48835")]
    #[bench::empty(args = (0usize), setup = setup_rust_09574207b5e48835)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09574207b5e48835)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09574207b5e48835)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09574207b5e48835)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09574207b5e48835)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09574207b5e48835)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09574207b5e48835)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09574207b5e48835)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09574207b5e48835)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09574207b5e48835)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09574207b5e48835)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09574207b5e48835)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09574207b5e48835)]
    fn rust_09574207b5e48835(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09574207b5e48835"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09574207b5e48835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09574207B5E48835,
        GROUP_NAME,
        "count_rust_v_09574207b5e48835"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09574207b5e48835)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09574207b5e48835)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09574207b5e48835)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09574207b5e48835)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09574207b5e48835)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09574207b5e48835)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09574207b5e48835)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09574207b5e48835)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09574207b5e48835)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09574207b5e48835)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09574207b5e48835)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09574207b5e48835)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09574207b5e48835)]
    fn reference_09574207b5e48835(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09574207b5e48835"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09574a07b5e495cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09574A07B5E495CD,
        GROUP_NAME,
        "count_rust_pattern_09574a07b5e495cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09574a07b5e495cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09574a07b5e495cd)]
    fn rust_09574a07b5e495cd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09574a07b5e495cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09574a07b5e495cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09574A07B5E495CD,
        GROUP_NAME,
        "count_rust_pattern_09574a07b5e495cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09574a07b5e495cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09574a07b5e495cd)]
    fn reference_09574a07b5e495cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09574a07b5e495cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a3eba78437b540d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A3EBA78437B540D,
        GROUP_NAME,
        "count_rust_revert_0a3eba78437b540d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a3eba78437b540d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a3eba78437b540d)]
    fn rust_0a3eba78437b540d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a3eba78437b540d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a3eba78437b540d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A3EBA78437B540D,
        GROUP_NAME,
        "count_rust_revert_0a3eba78437b540d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a3eba78437b540d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a3eba78437b540d)]
    fn reference_0a3eba78437b540d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a3eba78437b540d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ed863ca497da04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0ED863CA497DA04E, GROUP_NAME, "count_rust_panic_0ed863ca497da04e")]
    #[bench::empty(args = (0usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ed863ca497da04e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ed863ca497da04e)]
    fn rust_0ed863ca497da04e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ed863ca497da04e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ed863ca497da04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ED863CA497DA04E,
        GROUP_NAME,
        "count_rust_panic_0ed863ca497da04e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ed863ca497da04e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ed863ca497da04e)]
    fn reference_0ed863ca497da04e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ed863ca497da04e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1212268305629c15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1212268305629C15,
        GROUP_NAME,
        "count_rust_update_revision_1212268305629c15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1212268305629c15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1212268305629c15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1212268305629c15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1212268305629c15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1212268305629c15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1212268305629c15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1212268305629c15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1212268305629c15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1212268305629c15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1212268305629c15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1212268305629c15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1212268305629c15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1212268305629c15)]
    fn rust_1212268305629c15(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1212268305629c15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1212268305629c15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1212268305629C15,
        GROUP_NAME,
        "count_rust_update_revision_1212268305629c15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1212268305629c15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1212268305629c15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1212268305629c15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1212268305629c15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1212268305629c15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1212268305629c15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1212268305629c15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1212268305629c15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1212268305629c15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1212268305629c15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1212268305629c15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1212268305629c15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1212268305629c15)]
    fn reference_1212268305629c15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1212268305629c15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_131d0ee874ff46e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_131D0EE874FF46E2, GROUP_NAME, "count_rust_types_131d0ee874ff46e2")]
    #[bench::empty(args = (0usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_131d0ee874ff46e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_131d0ee874ff46e2)]
    fn rust_131d0ee874ff46e2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_131d0ee874ff46e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_131d0ee874ff46e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_131D0EE874FF46E2,
        GROUP_NAME,
        "count_rust_types_131d0ee874ff46e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_131d0ee874ff46e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_131d0ee874ff46e2)]
    fn reference_131d0ee874ff46e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_131d0ee874ff46e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14442e86323bec07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14442E86323BEC07,
        GROUP_NAME,
        "count_rust_update_github_codeql_action_14442e86323bec07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14442e86323bec07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14442e86323bec07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14442e86323bec07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14442e86323bec07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14442e86323bec07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14442e86323bec07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14442e86323bec07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14442e86323bec07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14442e86323bec07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14442e86323bec07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14442e86323bec07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14442e86323bec07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14442e86323bec07)]
    fn rust_14442e86323bec07(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14442e86323bec07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14442e86323bec07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14442E86323BEC07,
        GROUP_NAME,
        "count_rust_update_github_codeql_action_14442e86323bec07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14442e86323bec07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14442e86323bec07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14442e86323bec07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14442e86323bec07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14442e86323bec07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14442e86323bec07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14442e86323bec07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14442e86323bec07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14442e86323bec07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14442e86323bec07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14442e86323bec07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14442e86323bec07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14442e86323bec07)]
    fn reference_14442e86323bec07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14442e86323bec07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15c1a5199b79bf28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15C1A5199B79BF28,
        GROUP_NAME,
        "count_rust_npm_debug_log_15c1a5199b79bf28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15c1a5199b79bf28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15c1a5199b79bf28)]
    fn rust_15c1a5199b79bf28(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15c1a5199b79bf28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15c1a5199b79bf28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15C1A5199B79BF28,
        GROUP_NAME,
        "count_rust_npm_debug_log_15c1a5199b79bf28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15c1a5199b79bf28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15c1a5199b79bf28)]
    fn reference_15c1a5199b79bf28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15c1a5199b79bf28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_178d1b02d1eb8d91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_178D1B02D1EB8D91,
        GROUP_NAME,
        "count_rust_data_v_178d1b02d1eb8d91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_178d1b02d1eb8d91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_178d1b02d1eb8d91)]
    fn rust_178d1b02d1eb8d91(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_178d1b02d1eb8d91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_178d1b02d1eb8d91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_178D1B02D1EB8D91,
        GROUP_NAME,
        "count_rust_data_v_178d1b02d1eb8d91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_178d1b02d1eb8d91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_178d1b02d1eb8d91)]
    fn reference_178d1b02d1eb8d91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_178d1b02d1eb8d91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1862f1e0413280e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1862F1E0413280E6, GROUP_NAME, "count_rust_https_1862f1e0413280e6")]
    #[bench::empty(args = (0usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1862f1e0413280e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1862f1e0413280e6)]
    fn rust_1862f1e0413280e6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1862f1e0413280e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1862f1e0413280e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1862F1E0413280E6,
        GROUP_NAME,
        "count_rust_https_1862f1e0413280e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1862f1e0413280e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1862f1e0413280e6)]
    fn reference_1862f1e0413280e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1862f1e0413280e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b1a95c8a4d99431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B1A95C8A4D99431, GROUP_NAME, "count_rust_data_1b1a95c8a4d99431")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b1a95c8a4d99431)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b1a95c8a4d99431)]
    fn rust_1b1a95c8a4d99431(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b1a95c8a4d99431"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b1a95c8a4d99431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B1A95C8A4D99431,
        GROUP_NAME,
        "count_rust_data_1b1a95c8a4d99431"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b1a95c8a4d99431)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b1a95c8a4d99431)]
    fn reference_1b1a95c8a4d99431(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b1a95c8a4d99431"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d50978534ea965f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D50978534EA965F, GROUP_NAME, "count_rust_ms_1d50978534ea965f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d50978534ea965f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d50978534ea965f)]
    fn rust_1d50978534ea965f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d50978534ea965f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d50978534ea965f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D50978534EA965F,
        GROUP_NAME,
        "count_rust_ms_1d50978534ea965f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d50978534ea965f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d50978534ea965f)]
    fn reference_1d50978534ea965f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d50978534ea965f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_254e4d4dc4cfb857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_254E4D4DC4CFB857, GROUP_NAME, "count_rust_n_254e4d4dc4cfb857")]
    #[bench::empty(args = (0usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::space_run(args = (8usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::alternating(args = (10usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_254e4d4dc4cfb857)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_254e4d4dc4cfb857)]
    fn rust_254e4d4dc4cfb857(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_254e4d4dc4cfb857"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_254e4d4dc4cfb857(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_254E4D4DC4CFB857,
        GROUP_NAME,
        "count_rust_n_254e4d4dc4cfb857"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_254e4d4dc4cfb857)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_254e4d4dc4cfb857)]
    fn reference_254e4d4dc4cfb857(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_254e4d4dc4cfb857"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28b7414e579d8a51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28B7414E579D8A51,
        GROUP_NAME,
        "count_rust_pattern_28b7414e579d8a51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28b7414e579d8a51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28b7414e579d8a51)]
    fn rust_28b7414e579d8a51(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28b7414e579d8a51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28b7414e579d8a51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28B7414E579D8A51,
        GROUP_NAME,
        "count_rust_pattern_28b7414e579d8a51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28b7414e579d8a51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28b7414e579d8a51)]
    fn reference_28b7414e579d8a51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28b7414e579d8a51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_299d964d361cf90d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_299D964D361CF90D,
        GROUP_NAME,
        "count_rust_pattern_299d964d361cf90d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_299d964d361cf90d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_299d964d361cf90d)]
    fn rust_299d964d361cf90d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_299d964d361cf90d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_299d964d361cf90d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_299D964D361CF90D,
        GROUP_NAME,
        "count_rust_pattern_299d964d361cf90d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_299d964d361cf90d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_299d964d361cf90d)]
    fn reference_299d964d361cf90d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_299d964d361cf90d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b8ae7b82ac54960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B8AE7B82AC54960,
        GROUP_NAME,
        "count_rust_otpauth_2b8ae7b82ac54960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b8ae7b82ac54960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b8ae7b82ac54960)]
    fn rust_2b8ae7b82ac54960(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b8ae7b82ac54960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b8ae7b82ac54960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B8AE7B82AC54960,
        GROUP_NAME,
        "count_rust_otpauth_2b8ae7b82ac54960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b8ae7b82ac54960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b8ae7b82ac54960)]
    fn reference_2b8ae7b82ac54960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b8ae7b82ac54960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cda3e19903ba1c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CDA3E19903BA1C6, GROUP_NAME, "count_rust_git_2cda3e19903ba1c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cda3e19903ba1c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cda3e19903ba1c6)]
    fn rust_2cda3e19903ba1c6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cda3e19903ba1c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cda3e19903ba1c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CDA3E19903BA1C6,
        GROUP_NAME,
        "count_rust_git_2cda3e19903ba1c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cda3e19903ba1c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cda3e19903ba1c6)]
    fn reference_2cda3e19903ba1c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cda3e19903ba1c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f4da19635d51607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F4DA19635D51607,
        GROUP_NAME,
        "count_rust_rolldown_2f4da19635d51607"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f4da19635d51607)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f4da19635d51607)]
    fn rust_2f4da19635d51607(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f4da19635d51607"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f4da19635d51607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F4DA19635D51607,
        GROUP_NAME,
        "count_rust_rolldown_2f4da19635d51607"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f4da19635d51607)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f4da19635d51607)]
    fn reference_2f4da19635d51607(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f4da19635d51607"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_326c01d8b4fd8d95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_326C01D8B4FD8D95, GROUP_NAME, "count_rust_ctx_326c01d8b4fd8d95")]
    #[bench::empty(args = (0usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_326c01d8b4fd8d95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_326c01d8b4fd8d95)]
    fn rust_326c01d8b4fd8d95(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_326c01d8b4fd8d95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_326c01d8b4fd8d95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_326C01D8B4FD8D95,
        GROUP_NAME,
        "count_rust_ctx_326c01d8b4fd8d95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_326c01d8b4fd8d95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_326c01d8b4fd8d95)]
    fn reference_326c01d8b4fd8d95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_326c01d8b4fd8d95"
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
                criterion::BenchmarkId::new(RUST_022D49446AC4BC82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_022d49446ac4bc82(regime);
                    bencher.iter(|| rust_022d49446ac4bc82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_022D49446AC4BC82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_022d49446ac4bc82(regime);
                    bencher.iter(|| reference_022d49446ac4bc82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02353C4ED311DE0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02353c4ed311de0d(regime);
                    bencher.iter(|| rust_02353c4ed311de0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02353C4ED311DE0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02353c4ed311de0d(regime);
                    bencher.iter(|| reference_02353c4ed311de0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_039D32E4C7E4260C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_039d32e4c7e4260c(regime);
                    bencher.iter(|| rust_039d32e4c7e4260c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_039D32E4C7E4260C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_039d32e4c7e4260c(regime);
                    bencher.iter(|| reference_039d32e4c7e4260c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07C62839F8972A89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07c62839f8972a89(regime);
                    bencher.iter(|| rust_07c62839f8972a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07C62839F8972A89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07c62839f8972a89(regime);
                    bencher.iter(|| reference_07c62839f8972a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956EC07B5E3F613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956ec07b5e3f613(regime);
                    bencher.iter(|| rust_0956ec07b5e3f613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956EC07B5E3F613.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956ec07b5e3f613(regime);
                    bencher.iter(|| reference_0956ec07b5e3f613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956ED07B5E3F7C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956ed07b5e3f7c6(regime);
                    bencher.iter(|| rust_0956ed07b5e3f7c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956ED07B5E3F7C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956ed07b5e3f7c6(regime);
                    bencher.iter(|| reference_0956ed07b5e3f7c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956EE07B5E3F979.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956ee07b5e3f979(regime);
                    bencher.iter(|| rust_0956ee07b5e3f979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956EE07B5E3F979.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956ee07b5e3f979(regime);
                    bencher.iter(|| reference_0956ee07b5e3f979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956F107B5E3FE92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956f107b5e3fe92(regime);
                    bencher.iter(|| rust_0956f107b5e3fe92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956F107B5E3FE92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956f107b5e3fe92(regime);
                    bencher.iter(|| reference_0956f107b5e3fe92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956F207B5E40045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956f207b5e40045(regime);
                    bencher.iter(|| rust_0956f207b5e40045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956F207B5E40045.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956f207b5e40045(regime);
                    bencher.iter(|| reference_0956f207b5e40045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0956F707B5E408C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0956f707b5e408c4(regime);
                    bencher.iter(|| rust_0956f707b5e408c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956F707B5E408C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956f707b5e408c4(regime);
                    bencher.iter(|| reference_0956f707b5e408c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09570C07B5E42C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09570c07b5e42c73(regime);
                    bencher.iter(|| rust_09570c07b5e42c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09570C07B5E42C73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09570c07b5e42c73(regime);
                    bencher.iter(|| reference_09570c07b5e42c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09572907B5E45DBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09572907b5e45dba(regime);
                    bencher.iter(|| rust_09572907b5e45dba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09572907B5E45DBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09572907b5e45dba(regime);
                    bencher.iter(|| reference_09572907b5e45dba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09573E07B5E48169.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09573e07b5e48169(regime);
                    bencher.iter(|| rust_09573e07b5e48169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09573E07B5E48169.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09573e07b5e48169(regime);
                    bencher.iter(|| reference_09573e07b5e48169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09574207B5E48835.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09574207b5e48835(regime);
                    bencher.iter(|| rust_09574207b5e48835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09574207B5E48835.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09574207b5e48835(regime);
                    bencher.iter(|| reference_09574207b5e48835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09574A07B5E495CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09574a07b5e495cd(regime);
                    bencher.iter(|| rust_09574a07b5e495cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09574A07B5E495CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09574a07b5e495cd(regime);
                    bencher.iter(|| reference_09574a07b5e495cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A3EBA78437B540D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a3eba78437b540d(regime);
                    bencher.iter(|| rust_0a3eba78437b540d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A3EBA78437B540D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a3eba78437b540d(regime);
                    bencher.iter(|| reference_0a3eba78437b540d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ED863CA497DA04E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ed863ca497da04e(regime);
                    bencher.iter(|| rust_0ed863ca497da04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ED863CA497DA04E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ed863ca497da04e(regime);
                    bencher.iter(|| reference_0ed863ca497da04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1212268305629C15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1212268305629c15(regime);
                    bencher.iter(|| rust_1212268305629c15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1212268305629C15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1212268305629c15(regime);
                    bencher.iter(|| reference_1212268305629c15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_131D0EE874FF46E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_131d0ee874ff46e2(regime);
                    bencher.iter(|| rust_131d0ee874ff46e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_131D0EE874FF46E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_131d0ee874ff46e2(regime);
                    bencher.iter(|| reference_131d0ee874ff46e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14442E86323BEC07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14442e86323bec07(regime);
                    bencher.iter(|| rust_14442e86323bec07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14442E86323BEC07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14442e86323bec07(regime);
                    bencher.iter(|| reference_14442e86323bec07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15C1A5199B79BF28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15c1a5199b79bf28(regime);
                    bencher.iter(|| rust_15c1a5199b79bf28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15C1A5199B79BF28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15c1a5199b79bf28(regime);
                    bencher.iter(|| reference_15c1a5199b79bf28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_178D1B02D1EB8D91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_178d1b02d1eb8d91(regime);
                    bencher.iter(|| rust_178d1b02d1eb8d91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_178D1B02D1EB8D91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_178d1b02d1eb8d91(regime);
                    bencher.iter(|| reference_178d1b02d1eb8d91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1862F1E0413280E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1862f1e0413280e6(regime);
                    bencher.iter(|| rust_1862f1e0413280e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1862F1E0413280E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1862f1e0413280e6(regime);
                    bencher.iter(|| reference_1862f1e0413280e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B1A95C8A4D99431.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b1a95c8a4d99431(regime);
                    bencher.iter(|| rust_1b1a95c8a4d99431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B1A95C8A4D99431.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b1a95c8a4d99431(regime);
                    bencher.iter(|| reference_1b1a95c8a4d99431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D50978534EA965F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d50978534ea965f(regime);
                    bencher.iter(|| rust_1d50978534ea965f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D50978534EA965F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d50978534ea965f(regime);
                    bencher.iter(|| reference_1d50978534ea965f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_254E4D4DC4CFB857.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_254e4d4dc4cfb857(regime);
                    bencher.iter(|| rust_254e4d4dc4cfb857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_254E4D4DC4CFB857.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_254e4d4dc4cfb857(regime);
                    bencher.iter(|| reference_254e4d4dc4cfb857(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28B7414E579D8A51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28b7414e579d8a51(regime);
                    bencher.iter(|| rust_28b7414e579d8a51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28B7414E579D8A51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28b7414e579d8a51(regime);
                    bencher.iter(|| reference_28b7414e579d8a51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_299D964D361CF90D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_299d964d361cf90d(regime);
                    bencher.iter(|| rust_299d964d361cf90d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_299D964D361CF90D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_299d964d361cf90d(regime);
                    bencher.iter(|| reference_299d964d361cf90d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B8AE7B82AC54960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b8ae7b82ac54960(regime);
                    bencher.iter(|| rust_2b8ae7b82ac54960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B8AE7B82AC54960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b8ae7b82ac54960(regime);
                    bencher.iter(|| reference_2b8ae7b82ac54960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CDA3E19903BA1C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cda3e19903ba1c6(regime);
                    bencher.iter(|| rust_2cda3e19903ba1c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CDA3E19903BA1C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cda3e19903ba1c6(regime);
                    bencher.iter(|| reference_2cda3e19903ba1c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F4DA19635D51607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f4da19635d51607(regime);
                    bencher.iter(|| rust_2f4da19635d51607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F4DA19635D51607.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f4da19635d51607(regime);
                    bencher.iter(|| reference_2f4da19635d51607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_326C01D8B4FD8D95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_326c01d8b4fd8d95(regime);
                    bencher.iter(|| rust_326c01d8b4fd8d95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_326C01D8B4FD8D95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_326c01d8b4fd8d95(regime);
                    bencher.iter(|| reference_326c01d8b4fd8d95(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_022D49446AC4BC82 , REFERENCE_022D49446AC4BC82 , RUST_02353C4ED311DE0D , REFERENCE_02353C4ED311DE0D , RUST_039D32E4C7E4260C , REFERENCE_039D32E4C7E4260C , RUST_07C62839F8972A89 , REFERENCE_07C62839F8972A89 , RUST_0956EC07B5E3F613 , REFERENCE_0956EC07B5E3F613 , RUST_0956ED07B5E3F7C6 , REFERENCE_0956ED07B5E3F7C6 , RUST_0956EE07B5E3F979 , REFERENCE_0956EE07B5E3F979 , RUST_0956F107B5E3FE92 , REFERENCE_0956F107B5E3FE92 , RUST_0956F207B5E40045 , REFERENCE_0956F207B5E40045 , RUST_0956F707B5E408C4 , REFERENCE_0956F707B5E408C4 , RUST_09570C07B5E42C73 , REFERENCE_09570C07B5E42C73 , RUST_09572907B5E45DBA , REFERENCE_09572907B5E45DBA , RUST_09573E07B5E48169 , REFERENCE_09573E07B5E48169 , RUST_09574207B5E48835 , REFERENCE_09574207B5E48835 , RUST_09574A07B5E495CD , REFERENCE_09574A07B5E495CD , RUST_0A3EBA78437B540D , REFERENCE_0A3EBA78437B540D , RUST_0ED863CA497DA04E , REFERENCE_0ED863CA497DA04E , RUST_1212268305629C15 , REFERENCE_1212268305629C15 , RUST_131D0EE874FF46E2 , REFERENCE_131D0EE874FF46E2 , RUST_14442E86323BEC07 , REFERENCE_14442E86323BEC07 , RUST_15C1A5199B79BF28 , REFERENCE_15C1A5199B79BF28 , RUST_178D1B02D1EB8D91 , REFERENCE_178D1B02D1EB8D91 , RUST_1862F1E0413280E6 , REFERENCE_1862F1E0413280E6 , RUST_1B1A95C8A4D99431 , REFERENCE_1B1A95C8A4D99431 , RUST_1D50978534EA965F , REFERENCE_1D50978534EA965F , RUST_254E4D4DC4CFB857 , REFERENCE_254E4D4DC4CFB857 , RUST_28B7414E579D8A51 , REFERENCE_28B7414E579D8A51 , RUST_299D964D361CF90D , REFERENCE_299D964D361CF90D , RUST_2B8AE7B82AC54960 , REFERENCE_2B8AE7B82AC54960 , RUST_2CDA3E19903BA1C6 , REFERENCE_2CDA3E19903BA1C6 , RUST_2F4DA19635D51607 , REFERENCE_2F4DA19635D51607 , RUST_326C01D8B4FD8D95 , REFERENCE_326C01D8B4FD8D95] , } , } ,);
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
