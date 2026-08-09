//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_009";
regexity::regex!(Native0, "^environments\\.[^.]+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^environments\\.[^.]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^@[^\\\\/]+[\\\\/][^\\\\/]+", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^@[^\\\\/]+[\\\\/][^\\\\/]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^on\\w+\\s*=\\s*([^\\\"\\'>\\s]+)",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^on\\w+\\s*=\\s*([^\\\"\\'>\\s]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^on\\w+\\s*=\\s*\\'([^\\']+)\\'",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^on\\w+\\s*=\\s*\\'([^\\']+)\\'", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^on\\w+\\s*=\\s*\\\"([^\\\"]+)\\\"",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^on\\w+\\s*=\\s*\\\"([^\\\"]+)\\\"", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^data:application\\/json[^,]+base64,",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^data:application\\/json[^,]+base64,",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^Invalid \\S+ value\\.", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^Invalid \\S+ value\\.", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^-\\w+-", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^-\\w+-", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^#![^\\n]+\\r\\n", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^#![^\\n]+\\r\\n", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^@[^/]+\\/", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^@[^/]+\\/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^line \\d+:", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^line \\d+:", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^data:[^,]+,", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^data:[^,]+,", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^Partial .+ not found", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^Partial .+ not found", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^@@.+@@", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^@@.+@@", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^--.+=", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^--.+=", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^@layer [^{;]+\\{", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^@layer [^{;]+\\{", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^\\\\u\\{[\\da-f]+\\}$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\\\u\\{[\\da-f]+\\}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^Parse error on line \\d+:$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^Parse error on line \\d+:$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^pnpm-lock\\..+\\.yaml$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^pnpm-lock\\..+\\.yaml$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^PRETTIER_HTML_PLACEHOLDER_\\d+_\\d+_IN_JS$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^PRETTIER_HTML_PLACEHOLDER_\\d+_\\d+_IN_JS$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^@.+:.*$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^@.+:.*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^Update \\w+\\.js\\.?$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^Update \\w+\\.js\\.?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^E\\d{3}$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^E\\d{3}$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^#!.*?\\n", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^#!.*?\\n", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^data:.*?base64,", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^data:.*?base64,", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\(error occurred in '.*?' @ line \\d+ : column \\d+\\)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\(error occurred in '.*?' @ line \\d+ : column \\d+\\)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^version:\\s*(v\\d+\\.\\d+\\.\\d+).*$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^version:\\s*(v\\d+\\.\\d+\\.\\d+).*$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^gitdir:\\s*(.+)", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^gitdir:\\s*(.+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^virtual-module:.*", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^virtual-module:.*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\/\\/\\s*", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\/\\/\\s*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^:\\s*", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^:\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^Unexpected end of JSON.*", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^Unexpected end of JSON.*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12489usize,
        id: "cc114f0d350cd48e",
        pattern: "^environments\\.[^.]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 10654usize,
        id: "b4465424a5047e72",
        pattern: "^@[^\\\\/]+[\\\\/][^\\\\/]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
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
        index: 12753usize,
        id: "48699298a1a397d1",
        pattern: "^on\\w+\\s*=\\s*([^\\\"\\'>\\s]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 12755usize,
        id: "30cb32bc239dc818",
        pattern: "^on\\w+\\s*=\\s*\\'([^\\']+)\\'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 12754usize,
        id: "81f505b5165b1dd5",
        pattern: "^on\\w+\\s*=\\s*\\\"([^\\\"]+)\\\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 12458usize,
        id: "0d5ab95b268083f2",
        pattern: "^data:application\\/json[^,]+base64,",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/module-runner/sourcemap/interceptor.ts",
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
        index: 10786usize,
        id: "323e356c24495d41",
        pattern: "^Invalid \\S+ value\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/cli/format.js",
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
        index: 10363usize,
        id: "47150cca2811058d",
        pattern: "^-\\w+-",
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
        index: 8654usize,
        id: "631a2ab027a40d9e",
        pattern: "^#![^\\n]+\\r\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/bins/linker/src/index.ts",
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
        index: 10653usize,
        id: "7a7318ee0cf41e02",
        pattern: "^@[^/]+\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmexec/lib/get-bin-from-manifest.js",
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
        index: 12701usize,
        id: "7f88042b9dc95f64",
        pattern: "^line \\d+:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/languages/js/index.js",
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
        index: 12454usize,
        id: "a7dceb30ed59d694",
        pattern: "^data:[^,]+,",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 10824usize,
        id: "ad4703e4e6576a24",
        pattern: "^Partial .+ not found",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/content-entry-type.ts",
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
        index: 10650usize,
        id: "b575b68c7905801a",
        pattern: "^@@.+@@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/format-diff.js",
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
        index: 10324usize,
        id: "e94b0c6ce004ce73",
        pattern: "^--.+=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 10661usize,
        id: "ffcaeb3f54ede8c6",
        pattern: "^@layer [^{;]+\\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 11945usize,
        id: "2bb471da139acd7b",
        pattern: "^\\\\u\\{[\\da-f]+\\}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-misleading-character-class.js",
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
        index: 10823usize,
        id: "68fe18529a8b9cc8",
        pattern: "^Parse error on line \\d+:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/parser-glimmer.js",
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
        index: 12791usize,
        id: "af5b8357449eb610",
        pattern: "^pnpm-lock\\..+\\.yaml$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/lockfile/fs/src/gitBranchLockfile.ts",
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
        index: 10820usize,
        id: "66e4acab2a45988c",
        pattern: "^PRETTIER_HTML_PLACEHOLDER_\\d+_\\d+_IN_JS$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/utilities/index.js",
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
        index: 10642usize,
        id: "6659e877fb2d1492",
        pattern: "^@.+:.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/utilities/index.js",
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
        index: 10877usize,
        id: "ecd43ea7275db2e6",
        pattern: "^Update \\w+\\.js\\.?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 10712usize,
        id: "200679e1bb24850b",
        pattern: "^E\\d{3}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/doctor.js",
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
        index: 8652usize,
        id: "22191f4ef756be94",
        pattern: "^#!.*?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/completion.js",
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
        index: 12451usize,
        id: "5c90c5d163949e07",
        pattern: "^data:.*?base64,",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/wasm.ts",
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
        index: 11738usize,
        id: "f23d6885b4ed1355",
        pattern: "^\\(error occurred in '.*?' @ line \\d+ : column \\d+\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/parser-glimmer.js",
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
        index: 12938usize,
        id: "c994da2b9fa9ca04",
        pattern: "^version:\\s*(v\\d+\\.\\d+\\.\\d+).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 12548usize,
        id: "b380ba5dea5d9387",
        pattern: "^gitdir:\\s*(.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/network/git-utils/src/index.ts",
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
        index: 12940usize,
        id: "0a3f4e4ded0a468f",
        pattern: "^virtual-module:.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 11834usize,
        id: "1ed34a3bd422824a",
        pattern: "^\\/\\/\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 10547usize,
        id: "2e31d602152fdf82",
        pattern: "^:\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-styles.ts",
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
        index: 10874usize,
        id: "77e78f6409977ee6",
        pattern: "^Unexpected end of JSON.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/JSONParseError.js",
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
    fn setup_rust_cc114f0d350cd48e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC114F0D350CD48E,
        GROUP_NAME,
        "count_rust_environments_cc114f0d350cd48e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc114f0d350cd48e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc114f0d350cd48e)]
    fn rust_cc114f0d350cd48e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc114f0d350cd48e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc114f0d350cd48e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC114F0D350CD48E,
        GROUP_NAME,
        "count_rust_environments_cc114f0d350cd48e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc114f0d350cd48e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc114f0d350cd48e)]
    fn reference_cc114f0d350cd48e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc114f0d350cd48e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4465424a5047e72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4465424A5047E72,
        GROUP_NAME,
        "count_rust_pattern_b4465424a5047e72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4465424a5047e72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4465424a5047e72)]
    fn rust_b4465424a5047e72(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4465424a5047e72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4465424a5047e72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4465424A5047E72,
        GROUP_NAME,
        "count_rust_pattern_b4465424a5047e72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4465424a5047e72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4465424a5047e72)]
    fn reference_b4465424a5047e72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4465424a5047e72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48699298a1a397d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48699298A1A397D1,
        GROUP_NAME,
        "count_javascript_on_w_s_s_48699298a1a397d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48699298a1a397d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48699298a1a397d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48699298a1a397d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48699298a1a397d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48699298a1a397d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48699298a1a397d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48699298a1a397d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48699298a1a397d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_48699298a1a397d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48699298a1a397d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_48699298a1a397d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48699298a1a397d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48699298a1a397d1)]
    fn native_48699298a1a397d1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48699298a1a397d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48699298a1a397d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48699298A1A397D1,
        GROUP_NAME,
        "count_rust_on_w_s_s_48699298a1a397d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48699298a1a397d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48699298a1a397d1)]
    fn rust_48699298a1a397d1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48699298a1a397d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48699298a1a397d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48699298A1A397D1,
        GROUP_NAME,
        "count_rust_on_w_s_s_48699298a1a397d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48699298a1a397d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48699298a1a397d1)]
    fn reference_48699298a1a397d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48699298a1a397d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30cb32bc239dc818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30CB32BC239DC818,
        GROUP_NAME,
        "count_javascript_on_w_s_s_30cb32bc239dc818"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::space_run(args = (8usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::alternating(args = (10usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30cb32bc239dc818)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30cb32bc239dc818)]
    fn native_30cb32bc239dc818(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30cb32bc239dc818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30cb32bc239dc818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30CB32BC239DC818,
        GROUP_NAME,
        "count_rust_on_w_s_s_30cb32bc239dc818"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30cb32bc239dc818)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30cb32bc239dc818)]
    fn rust_30cb32bc239dc818(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30cb32bc239dc818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30cb32bc239dc818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30CB32BC239DC818,
        GROUP_NAME,
        "count_rust_on_w_s_s_30cb32bc239dc818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30cb32bc239dc818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30cb32bc239dc818)]
    fn reference_30cb32bc239dc818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30cb32bc239dc818"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81f505b5165b1dd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81F505B5165B1DD5,
        GROUP_NAME,
        "count_javascript_on_w_s_s_81f505b5165b1dd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81f505b5165b1dd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81f505b5165b1dd5)]
    fn native_81f505b5165b1dd5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81f505b5165b1dd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81f505b5165b1dd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81F505B5165B1DD5,
        GROUP_NAME,
        "count_rust_on_w_s_s_81f505b5165b1dd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81f505b5165b1dd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81f505b5165b1dd5)]
    fn rust_81f505b5165b1dd5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81f505b5165b1dd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81f505b5165b1dd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81F505B5165B1DD5,
        GROUP_NAME,
        "count_rust_on_w_s_s_81f505b5165b1dd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81f505b5165b1dd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81f505b5165b1dd5)]
    fn reference_81f505b5165b1dd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81f505b5165b1dd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d5ab95b268083f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D5AB95B268083F2,
        GROUP_NAME,
        "count_rust_data_application_json_base64_0d5ab95b268083f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d5ab95b268083f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d5ab95b268083f2)]
    fn rust_0d5ab95b268083f2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d5ab95b268083f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d5ab95b268083f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D5AB95B268083F2,
        GROUP_NAME,
        "count_rust_data_application_json_base64_0d5ab95b268083f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d5ab95b268083f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d5ab95b268083f2)]
    fn reference_0d5ab95b268083f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d5ab95b268083f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_323e356c24495d41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_323E356C24495D41,
        GROUP_NAME,
        "count_javascript_invalid_s_value_323e356c24495d41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_323e356c24495d41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_323e356c24495d41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_323e356c24495d41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_323e356c24495d41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_323e356c24495d41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_323e356c24495d41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_323e356c24495d41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_323e356c24495d41)]
    #[bench::space_run(args = (8usize), setup = setup_native_323e356c24495d41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_323e356c24495d41)]
    #[bench::alternating(args = (10usize), setup = setup_native_323e356c24495d41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_323e356c24495d41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_323e356c24495d41)]
    fn native_323e356c24495d41(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_323e356c24495d41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_323e356c24495d41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_323E356C24495D41,
        GROUP_NAME,
        "count_rust_invalid_s_value_323e356c24495d41"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_323e356c24495d41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_323e356c24495d41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_323e356c24495d41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_323e356c24495d41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_323e356c24495d41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_323e356c24495d41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_323e356c24495d41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_323e356c24495d41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_323e356c24495d41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_323e356c24495d41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_323e356c24495d41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_323e356c24495d41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_323e356c24495d41)]
    fn rust_323e356c24495d41(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_323e356c24495d41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_323e356c24495d41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_323E356C24495D41,
        GROUP_NAME,
        "count_rust_invalid_s_value_323e356c24495d41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_323e356c24495d41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_323e356c24495d41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_323e356c24495d41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_323e356c24495d41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_323e356c24495d41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_323e356c24495d41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_323e356c24495d41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_323e356c24495d41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_323e356c24495d41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_323e356c24495d41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_323e356c24495d41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_323e356c24495d41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_323e356c24495d41)]
    fn reference_323e356c24495d41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_323e356c24495d41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47150cca2811058d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47150CCA2811058D,
        GROUP_NAME,
        "count_javascript_w_47150cca2811058d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47150cca2811058d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47150cca2811058d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47150cca2811058d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47150cca2811058d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47150cca2811058d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47150cca2811058d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47150cca2811058d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47150cca2811058d)]
    #[bench::space_run(args = (8usize), setup = setup_native_47150cca2811058d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47150cca2811058d)]
    #[bench::alternating(args = (10usize), setup = setup_native_47150cca2811058d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47150cca2811058d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47150cca2811058d)]
    fn native_47150cca2811058d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47150cca2811058d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47150cca2811058d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_47150CCA2811058D, GROUP_NAME, "count_rust_w_47150cca2811058d")]
    #[bench::empty(args = (0usize), setup = setup_rust_47150cca2811058d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47150cca2811058d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47150cca2811058d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47150cca2811058d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47150cca2811058d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47150cca2811058d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47150cca2811058d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47150cca2811058d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47150cca2811058d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47150cca2811058d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47150cca2811058d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47150cca2811058d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47150cca2811058d)]
    fn rust_47150cca2811058d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47150cca2811058d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47150cca2811058d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47150CCA2811058D,
        GROUP_NAME,
        "count_rust_w_47150cca2811058d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47150cca2811058d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47150cca2811058d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47150cca2811058d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47150cca2811058d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47150cca2811058d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47150cca2811058d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47150cca2811058d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47150cca2811058d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47150cca2811058d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47150cca2811058d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47150cca2811058d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47150cca2811058d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47150cca2811058d)]
    fn reference_47150cca2811058d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47150cca2811058d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_631a2ab027a40d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_631A2AB027A40D9E, GROUP_NAME, "count_rust_n_r_n_631a2ab027a40d9e")]
    #[bench::empty(args = (0usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_631a2ab027a40d9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_631a2ab027a40d9e)]
    fn rust_631a2ab027a40d9e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_631a2ab027a40d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_631a2ab027a40d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_631A2AB027A40D9E,
        GROUP_NAME,
        "count_rust_n_r_n_631a2ab027a40d9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_631a2ab027a40d9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_631a2ab027a40d9e)]
    fn reference_631a2ab027a40d9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_631a2ab027a40d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a7318ee0cf41e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A7318EE0CF41E02,
        GROUP_NAME,
        "count_rust_pattern_7a7318ee0cf41e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a7318ee0cf41e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a7318ee0cf41e02)]
    fn rust_7a7318ee0cf41e02(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a7318ee0cf41e02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a7318ee0cf41e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A7318EE0CF41E02,
        GROUP_NAME,
        "count_rust_pattern_7a7318ee0cf41e02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a7318ee0cf41e02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a7318ee0cf41e02)]
    fn reference_7a7318ee0cf41e02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a7318ee0cf41e02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f88042b9dc95f64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F88042B9DC95F64,
        GROUP_NAME,
        "count_javascript_line_d_7f88042b9dc95f64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f88042b9dc95f64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f88042b9dc95f64)]
    fn native_7f88042b9dc95f64(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f88042b9dc95f64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f88042b9dc95f64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F88042B9DC95F64,
        GROUP_NAME,
        "count_rust_line_d_7f88042b9dc95f64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f88042b9dc95f64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f88042b9dc95f64)]
    fn rust_7f88042b9dc95f64(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f88042b9dc95f64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f88042b9dc95f64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F88042B9DC95F64,
        GROUP_NAME,
        "count_rust_line_d_7f88042b9dc95f64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f88042b9dc95f64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f88042b9dc95f64)]
    fn reference_7f88042b9dc95f64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f88042b9dc95f64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7dceb30ed59d694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7DCEB30ED59D694, GROUP_NAME, "count_rust_data_a7dceb30ed59d694")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7dceb30ed59d694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7dceb30ed59d694)]
    fn rust_a7dceb30ed59d694(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7dceb30ed59d694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7dceb30ed59d694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7DCEB30ED59D694,
        GROUP_NAME,
        "count_rust_data_a7dceb30ed59d694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7dceb30ed59d694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7dceb30ed59d694)]
    fn reference_a7dceb30ed59d694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7dceb30ed59d694"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad4703e4e6576a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD4703E4E6576A24,
        GROUP_NAME,
        "count_javascript_partial_not_found_ad4703e4e6576a24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad4703e4e6576a24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad4703e4e6576a24)]
    fn native_ad4703e4e6576a24(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad4703e4e6576a24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad4703e4e6576a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD4703E4E6576A24,
        GROUP_NAME,
        "count_rust_partial_not_found_ad4703e4e6576a24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad4703e4e6576a24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad4703e4e6576a24)]
    fn rust_ad4703e4e6576a24(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad4703e4e6576a24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad4703e4e6576a24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD4703E4E6576A24,
        GROUP_NAME,
        "count_rust_partial_not_found_ad4703e4e6576a24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad4703e4e6576a24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad4703e4e6576a24)]
    fn reference_ad4703e4e6576a24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad4703e4e6576a24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b575b68c7905801a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B575B68C7905801A,
        GROUP_NAME,
        "count_javascript_pattern_b575b68c7905801a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b575b68c7905801a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b575b68c7905801a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b575b68c7905801a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b575b68c7905801a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b575b68c7905801a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b575b68c7905801a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b575b68c7905801a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b575b68c7905801a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b575b68c7905801a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b575b68c7905801a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b575b68c7905801a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b575b68c7905801a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b575b68c7905801a)]
    fn native_b575b68c7905801a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b575b68c7905801a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b575b68c7905801a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B575B68C7905801A,
        GROUP_NAME,
        "count_rust_pattern_b575b68c7905801a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b575b68c7905801a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b575b68c7905801a)]
    fn rust_b575b68c7905801a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b575b68c7905801a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b575b68c7905801a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B575B68C7905801A,
        GROUP_NAME,
        "count_rust_pattern_b575b68c7905801a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b575b68c7905801a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b575b68c7905801a)]
    fn reference_b575b68c7905801a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b575b68c7905801a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e94b0c6ce004ce73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E94B0C6CE004CE73,
        GROUP_NAME,
        "count_javascript_pattern_e94b0c6ce004ce73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::space_run(args = (8usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::alternating(args = (10usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e94b0c6ce004ce73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e94b0c6ce004ce73)]
    fn native_e94b0c6ce004ce73(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e94b0c6ce004ce73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e94b0c6ce004ce73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E94B0C6CE004CE73,
        GROUP_NAME,
        "count_rust_pattern_e94b0c6ce004ce73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e94b0c6ce004ce73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e94b0c6ce004ce73)]
    fn rust_e94b0c6ce004ce73(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e94b0c6ce004ce73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e94b0c6ce004ce73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E94B0C6CE004CE73,
        GROUP_NAME,
        "count_rust_pattern_e94b0c6ce004ce73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e94b0c6ce004ce73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e94b0c6ce004ce73)]
    fn reference_e94b0c6ce004ce73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e94b0c6ce004ce73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffcaeb3f54ede8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFCAEB3F54EDE8C6, GROUP_NAME, "count_rust_layer_ffcaeb3f54ede8c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffcaeb3f54ede8c6)]
    fn rust_ffcaeb3f54ede8c6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffcaeb3f54ede8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffcaeb3f54ede8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFCAEB3F54EDE8C6,
        GROUP_NAME,
        "count_rust_layer_ffcaeb3f54ede8c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffcaeb3f54ede8c6)]
    fn reference_ffcaeb3f54ede8c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffcaeb3f54ede8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bb471da139acd7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BB471DA139ACD7B,
        GROUP_NAME,
        "count_javascript_u_da_f_2bb471da139acd7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bb471da139acd7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bb471da139acd7b)]
    fn native_2bb471da139acd7b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bb471da139acd7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bb471da139acd7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BB471DA139ACD7B,
        GROUP_NAME,
        "count_rust_u_da_f_2bb471da139acd7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bb471da139acd7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bb471da139acd7b)]
    fn rust_2bb471da139acd7b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bb471da139acd7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bb471da139acd7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BB471DA139ACD7B,
        GROUP_NAME,
        "count_rust_u_da_f_2bb471da139acd7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bb471da139acd7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bb471da139acd7b)]
    fn reference_2bb471da139acd7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bb471da139acd7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68fe18529a8b9cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68FE18529A8B9CC8,
        GROUP_NAME,
        "count_javascript_parse_error_on_line_68fe18529a8b9cc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68fe18529a8b9cc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68fe18529a8b9cc8)]
    fn native_68fe18529a8b9cc8(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68fe18529a8b9cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68fe18529a8b9cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68FE18529A8B9CC8,
        GROUP_NAME,
        "count_rust_parse_error_on_line_68fe18529a8b9cc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68fe18529a8b9cc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68fe18529a8b9cc8)]
    fn rust_68fe18529a8b9cc8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68fe18529a8b9cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68fe18529a8b9cc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68FE18529A8B9CC8,
        GROUP_NAME,
        "count_rust_parse_error_on_line_68fe18529a8b9cc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68fe18529a8b9cc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68fe18529a8b9cc8)]
    fn reference_68fe18529a8b9cc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68fe18529a8b9cc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af5b8357449eb610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF5B8357449EB610,
        GROUP_NAME,
        "count_javascript_pnpm_lock_yaml_af5b8357449eb610"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af5b8357449eb610)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af5b8357449eb610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af5b8357449eb610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af5b8357449eb610)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af5b8357449eb610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af5b8357449eb610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af5b8357449eb610)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af5b8357449eb610)]
    #[bench::space_run(args = (8usize), setup = setup_native_af5b8357449eb610)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af5b8357449eb610)]
    #[bench::alternating(args = (10usize), setup = setup_native_af5b8357449eb610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af5b8357449eb610)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af5b8357449eb610)]
    fn native_af5b8357449eb610(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af5b8357449eb610"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af5b8357449eb610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF5B8357449EB610,
        GROUP_NAME,
        "count_rust_pnpm_lock_yaml_af5b8357449eb610"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af5b8357449eb610)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af5b8357449eb610)]
    fn rust_af5b8357449eb610(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af5b8357449eb610"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af5b8357449eb610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF5B8357449EB610,
        GROUP_NAME,
        "count_rust_pnpm_lock_yaml_af5b8357449eb610"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af5b8357449eb610)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af5b8357449eb610)]
    fn reference_af5b8357449eb610(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af5b8357449eb610"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66e4acab2a45988c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66E4ACAB2A45988C,
        GROUP_NAME,
        "count_javascript_prettier_html_placeholder_d_66e4acab2a45988c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::space_run(args = (8usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::alternating(args = (10usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66e4acab2a45988c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66e4acab2a45988c)]
    fn native_66e4acab2a45988c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66e4acab2a45988c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66e4acab2a45988c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66E4ACAB2A45988C,
        GROUP_NAME,
        "count_rust_prettier_html_placeholder_d_66e4acab2a45988c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66e4acab2a45988c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66e4acab2a45988c)]
    fn rust_66e4acab2a45988c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66e4acab2a45988c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66e4acab2a45988c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66E4ACAB2A45988C,
        GROUP_NAME,
        "count_rust_prettier_html_placeholder_d_66e4acab2a45988c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66e4acab2a45988c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66e4acab2a45988c)]
    fn reference_66e4acab2a45988c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66e4acab2a45988c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6659e877fb2d1492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6659E877FB2D1492,
        GROUP_NAME,
        "count_javascript_pattern_6659e877fb2d1492"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::space_run(args = (8usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::alternating(args = (10usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6659e877fb2d1492)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6659e877fb2d1492)]
    fn native_6659e877fb2d1492(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6659e877fb2d1492"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6659e877fb2d1492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6659E877FB2D1492,
        GROUP_NAME,
        "count_rust_pattern_6659e877fb2d1492"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6659e877fb2d1492)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6659e877fb2d1492)]
    fn rust_6659e877fb2d1492(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6659e877fb2d1492"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6659e877fb2d1492(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6659E877FB2D1492,
        GROUP_NAME,
        "count_rust_pattern_6659e877fb2d1492"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6659e877fb2d1492)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6659e877fb2d1492)]
    fn reference_6659e877fb2d1492(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6659e877fb2d1492"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecd43ea7275db2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECD43EA7275DB2E6,
        GROUP_NAME,
        "count_javascript_update_w_js_ecd43ea7275db2e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecd43ea7275db2e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecd43ea7275db2e6)]
    fn native_ecd43ea7275db2e6(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecd43ea7275db2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecd43ea7275db2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECD43EA7275DB2E6,
        GROUP_NAME,
        "count_rust_update_w_js_ecd43ea7275db2e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecd43ea7275db2e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecd43ea7275db2e6)]
    fn rust_ecd43ea7275db2e6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecd43ea7275db2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecd43ea7275db2e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECD43EA7275DB2E6,
        GROUP_NAME,
        "count_rust_update_w_js_ecd43ea7275db2e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecd43ea7275db2e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecd43ea7275db2e6)]
    fn reference_ecd43ea7275db2e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecd43ea7275db2e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_200679e1bb24850b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_200679E1BB24850B,
        GROUP_NAME,
        "count_javascript_e_d_3_200679e1bb24850b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_200679e1bb24850b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_200679e1bb24850b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_200679e1bb24850b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_200679e1bb24850b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_200679e1bb24850b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_200679e1bb24850b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_200679e1bb24850b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_200679e1bb24850b)]
    #[bench::space_run(args = (8usize), setup = setup_native_200679e1bb24850b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_200679e1bb24850b)]
    #[bench::alternating(args = (10usize), setup = setup_native_200679e1bb24850b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_200679e1bb24850b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_200679e1bb24850b)]
    fn native_200679e1bb24850b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_200679e1bb24850b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_200679e1bb24850b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_200679E1BB24850B, GROUP_NAME, "count_rust_e_d_3_200679e1bb24850b")]
    #[bench::empty(args = (0usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_200679e1bb24850b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_200679e1bb24850b)]
    fn rust_200679e1bb24850b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_200679e1bb24850b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_200679e1bb24850b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_200679E1BB24850B,
        GROUP_NAME,
        "count_rust_e_d_3_200679e1bb24850b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_200679e1bb24850b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_200679e1bb24850b)]
    fn reference_200679e1bb24850b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_200679e1bb24850b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22191f4ef756be94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22191F4EF756BE94,
        GROUP_NAME,
        "count_javascript_n_22191f4ef756be94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22191f4ef756be94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22191f4ef756be94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22191f4ef756be94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22191f4ef756be94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22191f4ef756be94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22191f4ef756be94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22191f4ef756be94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22191f4ef756be94)]
    #[bench::space_run(args = (8usize), setup = setup_native_22191f4ef756be94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22191f4ef756be94)]
    #[bench::alternating(args = (10usize), setup = setup_native_22191f4ef756be94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22191f4ef756be94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22191f4ef756be94)]
    fn native_22191f4ef756be94(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22191f4ef756be94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22191f4ef756be94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_22191F4EF756BE94, GROUP_NAME, "count_rust_n_22191f4ef756be94")]
    #[bench::empty(args = (0usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22191f4ef756be94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22191f4ef756be94)]
    fn rust_22191f4ef756be94(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22191f4ef756be94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22191f4ef756be94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22191F4EF756BE94,
        GROUP_NAME,
        "count_rust_n_22191f4ef756be94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22191f4ef756be94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22191f4ef756be94)]
    fn reference_22191f4ef756be94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22191f4ef756be94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c90c5d163949e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C90C5D163949E07,
        GROUP_NAME,
        "count_javascript_data_base64_5c90c5d163949e07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c90c5d163949e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c90c5d163949e07)]
    fn native_5c90c5d163949e07(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c90c5d163949e07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c90c5d163949e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C90C5D163949E07,
        GROUP_NAME,
        "count_rust_data_base64_5c90c5d163949e07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c90c5d163949e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c90c5d163949e07)]
    fn rust_5c90c5d163949e07(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c90c5d163949e07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c90c5d163949e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C90C5D163949E07,
        GROUP_NAME,
        "count_rust_data_base64_5c90c5d163949e07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c90c5d163949e07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c90c5d163949e07)]
    fn reference_5c90c5d163949e07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c90c5d163949e07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f23d6885b4ed1355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F23D6885B4ED1355,
        GROUP_NAME,
        "count_javascript_error_occurred_in_line_f23d6885b4ed1355"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::space_run(args = (8usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::alternating(args = (10usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f23d6885b4ed1355)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f23d6885b4ed1355)]
    fn native_f23d6885b4ed1355(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f23d6885b4ed1355"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f23d6885b4ed1355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F23D6885B4ED1355,
        GROUP_NAME,
        "count_rust_error_occurred_in_line_f23d6885b4ed1355"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f23d6885b4ed1355)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f23d6885b4ed1355)]
    fn rust_f23d6885b4ed1355(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f23d6885b4ed1355"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f23d6885b4ed1355(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F23D6885B4ED1355,
        GROUP_NAME,
        "count_rust_error_occurred_in_line_f23d6885b4ed1355"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f23d6885b4ed1355)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f23d6885b4ed1355)]
    fn reference_f23d6885b4ed1355(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f23d6885b4ed1355"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c994da2b9fa9ca04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C994DA2B9FA9CA04,
        GROUP_NAME,
        "count_javascript_version_s_v_d_c994da2b9fa9ca04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::space_run(args = (8usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::alternating(args = (10usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c994da2b9fa9ca04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c994da2b9fa9ca04)]
    fn native_c994da2b9fa9ca04(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c994da2b9fa9ca04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c994da2b9fa9ca04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C994DA2B9FA9CA04,
        GROUP_NAME,
        "count_rust_version_s_v_d_c994da2b9fa9ca04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c994da2b9fa9ca04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c994da2b9fa9ca04)]
    fn rust_c994da2b9fa9ca04(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c994da2b9fa9ca04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c994da2b9fa9ca04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C994DA2B9FA9CA04,
        GROUP_NAME,
        "count_rust_version_s_v_d_c994da2b9fa9ca04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c994da2b9fa9ca04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c994da2b9fa9ca04)]
    fn reference_c994da2b9fa9ca04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c994da2b9fa9ca04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b380ba5dea5d9387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B380BA5DEA5D9387,
        GROUP_NAME,
        "count_javascript_gitdir_s_b380ba5dea5d9387"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::space_run(args = (8usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::alternating(args = (10usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b380ba5dea5d9387)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b380ba5dea5d9387)]
    fn native_b380ba5dea5d9387(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b380ba5dea5d9387"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b380ba5dea5d9387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B380BA5DEA5D9387,
        GROUP_NAME,
        "count_rust_gitdir_s_b380ba5dea5d9387"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b380ba5dea5d9387)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b380ba5dea5d9387)]
    fn rust_b380ba5dea5d9387(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b380ba5dea5d9387"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b380ba5dea5d9387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B380BA5DEA5D9387,
        GROUP_NAME,
        "count_rust_gitdir_s_b380ba5dea5d9387"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b380ba5dea5d9387)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b380ba5dea5d9387)]
    fn reference_b380ba5dea5d9387(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b380ba5dea5d9387"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a3f4e4ded0a468f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A3F4E4DED0A468F,
        GROUP_NAME,
        "count_javascript_virtual_module_0a3f4e4ded0a468f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a3f4e4ded0a468f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a3f4e4ded0a468f)]
    fn native_0a3f4e4ded0a468f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a3f4e4ded0a468f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a3f4e4ded0a468f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A3F4E4DED0A468F,
        GROUP_NAME,
        "count_rust_virtual_module_0a3f4e4ded0a468f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a3f4e4ded0a468f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a3f4e4ded0a468f)]
    fn rust_0a3f4e4ded0a468f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a3f4e4ded0a468f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a3f4e4ded0a468f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A3F4E4DED0A468F,
        GROUP_NAME,
        "count_rust_virtual_module_0a3f4e4ded0a468f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a3f4e4ded0a468f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a3f4e4ded0a468f)]
    fn reference_0a3f4e4ded0a468f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a3f4e4ded0a468f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ed34a3bd422824a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1ED34A3BD422824A,
        GROUP_NAME,
        "count_javascript_s_1ed34a3bd422824a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ed34a3bd422824a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ed34a3bd422824a)]
    fn native_1ed34a3bd422824a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ed34a3bd422824a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ed34a3bd422824a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1ED34A3BD422824A, GROUP_NAME, "count_rust_s_1ed34a3bd422824a")]
    #[bench::empty(args = (0usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ed34a3bd422824a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ed34a3bd422824a)]
    fn rust_1ed34a3bd422824a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ed34a3bd422824a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ed34a3bd422824a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ED34A3BD422824A,
        GROUP_NAME,
        "count_rust_s_1ed34a3bd422824a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ed34a3bd422824a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ed34a3bd422824a)]
    fn reference_1ed34a3bd422824a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ed34a3bd422824a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e31d602152fdf82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E31D602152FDF82,
        GROUP_NAME,
        "count_javascript_s_2e31d602152fdf82"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e31d602152fdf82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e31d602152fdf82)]
    fn native_2e31d602152fdf82(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e31d602152fdf82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e31d602152fdf82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E31D602152FDF82, GROUP_NAME, "count_rust_s_2e31d602152fdf82")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e31d602152fdf82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e31d602152fdf82)]
    fn rust_2e31d602152fdf82(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e31d602152fdf82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e31d602152fdf82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E31D602152FDF82,
        GROUP_NAME,
        "count_rust_s_2e31d602152fdf82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e31d602152fdf82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e31d602152fdf82)]
    fn reference_2e31d602152fdf82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e31d602152fdf82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77e78f6409977ee6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77E78F6409977EE6,
        GROUP_NAME,
        "count_javascript_unexpected_end_of_json_77e78f6409977ee6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::space_run(args = (8usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::alternating(args = (10usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77e78f6409977ee6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77e78f6409977ee6)]
    fn native_77e78f6409977ee6(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77e78f6409977ee6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77e78f6409977ee6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77E78F6409977EE6,
        GROUP_NAME,
        "count_rust_unexpected_end_of_json_77e78f6409977ee6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77e78f6409977ee6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77e78f6409977ee6)]
    fn rust_77e78f6409977ee6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77e78f6409977ee6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77e78f6409977ee6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77E78F6409977EE6,
        GROUP_NAME,
        "count_rust_unexpected_end_of_json_77e78f6409977ee6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77e78f6409977ee6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77e78f6409977ee6)]
    fn reference_77e78f6409977ee6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77e78f6409977ee6"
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
                criterion::BenchmarkId::new(RUST_CC114F0D350CD48E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc114f0d350cd48e(regime);
                    bencher.iter(|| rust_cc114f0d350cd48e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC114F0D350CD48E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc114f0d350cd48e(regime);
                    bencher.iter(|| reference_cc114f0d350cd48e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4465424A5047E72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4465424a5047e72(regime);
                    bencher.iter(|| rust_b4465424a5047e72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4465424A5047E72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4465424a5047e72(regime);
                    bencher.iter(|| reference_b4465424a5047e72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48699298A1A397D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48699298a1a397d1(regime);
                    bencher.iter(|| native_48699298a1a397d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48699298A1A397D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48699298a1a397d1(regime);
                    bencher.iter(|| rust_48699298a1a397d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48699298A1A397D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48699298a1a397d1(regime);
                    bencher.iter(|| reference_48699298a1a397d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30CB32BC239DC818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30cb32bc239dc818(regime);
                    bencher.iter(|| native_30cb32bc239dc818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30CB32BC239DC818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30cb32bc239dc818(regime);
                    bencher.iter(|| rust_30cb32bc239dc818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30CB32BC239DC818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30cb32bc239dc818(regime);
                    bencher.iter(|| reference_30cb32bc239dc818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81F505B5165B1DD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81f505b5165b1dd5(regime);
                    bencher.iter(|| native_81f505b5165b1dd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81F505B5165B1DD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81f505b5165b1dd5(regime);
                    bencher.iter(|| rust_81f505b5165b1dd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81F505B5165B1DD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81f505b5165b1dd5(regime);
                    bencher.iter(|| reference_81f505b5165b1dd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D5AB95B268083F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d5ab95b268083f2(regime);
                    bencher.iter(|| rust_0d5ab95b268083f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D5AB95B268083F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d5ab95b268083f2(regime);
                    bencher.iter(|| reference_0d5ab95b268083f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_323E356C24495D41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_323e356c24495d41(regime);
                    bencher.iter(|| native_323e356c24495d41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_323E356C24495D41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_323e356c24495d41(regime);
                    bencher.iter(|| rust_323e356c24495d41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_323E356C24495D41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_323e356c24495d41(regime);
                    bencher.iter(|| reference_323e356c24495d41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47150CCA2811058D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47150cca2811058d(regime);
                    bencher.iter(|| native_47150cca2811058d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47150CCA2811058D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47150cca2811058d(regime);
                    bencher.iter(|| rust_47150cca2811058d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47150CCA2811058D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47150cca2811058d(regime);
                    bencher.iter(|| reference_47150cca2811058d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_631A2AB027A40D9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_631a2ab027a40d9e(regime);
                    bencher.iter(|| rust_631a2ab027a40d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_631A2AB027A40D9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_631a2ab027a40d9e(regime);
                    bencher.iter(|| reference_631a2ab027a40d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A7318EE0CF41E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a7318ee0cf41e02(regime);
                    bencher.iter(|| rust_7a7318ee0cf41e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A7318EE0CF41E02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a7318ee0cf41e02(regime);
                    bencher.iter(|| reference_7a7318ee0cf41e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F88042B9DC95F64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f88042b9dc95f64(regime);
                    bencher.iter(|| native_7f88042b9dc95f64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F88042B9DC95F64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f88042b9dc95f64(regime);
                    bencher.iter(|| rust_7f88042b9dc95f64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F88042B9DC95F64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f88042b9dc95f64(regime);
                    bencher.iter(|| reference_7f88042b9dc95f64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7DCEB30ED59D694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7dceb30ed59d694(regime);
                    bencher.iter(|| rust_a7dceb30ed59d694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7DCEB30ED59D694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7dceb30ed59d694(regime);
                    bencher.iter(|| reference_a7dceb30ed59d694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD4703E4E6576A24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad4703e4e6576a24(regime);
                    bencher.iter(|| native_ad4703e4e6576a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD4703E4E6576A24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad4703e4e6576a24(regime);
                    bencher.iter(|| rust_ad4703e4e6576a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD4703E4E6576A24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad4703e4e6576a24(regime);
                    bencher.iter(|| reference_ad4703e4e6576a24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B575B68C7905801A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b575b68c7905801a(regime);
                    bencher.iter(|| native_b575b68c7905801a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B575B68C7905801A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b575b68c7905801a(regime);
                    bencher.iter(|| rust_b575b68c7905801a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B575B68C7905801A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b575b68c7905801a(regime);
                    bencher.iter(|| reference_b575b68c7905801a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E94B0C6CE004CE73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e94b0c6ce004ce73(regime);
                    bencher.iter(|| native_e94b0c6ce004ce73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E94B0C6CE004CE73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e94b0c6ce004ce73(regime);
                    bencher.iter(|| rust_e94b0c6ce004ce73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E94B0C6CE004CE73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e94b0c6ce004ce73(regime);
                    bencher.iter(|| reference_e94b0c6ce004ce73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFCAEB3F54EDE8C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffcaeb3f54ede8c6(regime);
                    bencher.iter(|| rust_ffcaeb3f54ede8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFCAEB3F54EDE8C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffcaeb3f54ede8c6(regime);
                    bencher.iter(|| reference_ffcaeb3f54ede8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BB471DA139ACD7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bb471da139acd7b(regime);
                    bencher.iter(|| native_2bb471da139acd7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BB471DA139ACD7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bb471da139acd7b(regime);
                    bencher.iter(|| rust_2bb471da139acd7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BB471DA139ACD7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bb471da139acd7b(regime);
                    bencher.iter(|| reference_2bb471da139acd7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68FE18529A8B9CC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68fe18529a8b9cc8(regime);
                    bencher.iter(|| native_68fe18529a8b9cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68FE18529A8B9CC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68fe18529a8b9cc8(regime);
                    bencher.iter(|| rust_68fe18529a8b9cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68FE18529A8B9CC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68fe18529a8b9cc8(regime);
                    bencher.iter(|| reference_68fe18529a8b9cc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF5B8357449EB610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af5b8357449eb610(regime);
                    bencher.iter(|| native_af5b8357449eb610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF5B8357449EB610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af5b8357449eb610(regime);
                    bencher.iter(|| rust_af5b8357449eb610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF5B8357449EB610.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af5b8357449eb610(regime);
                    bencher.iter(|| reference_af5b8357449eb610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66E4ACAB2A45988C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66e4acab2a45988c(regime);
                    bencher.iter(|| native_66e4acab2a45988c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66E4ACAB2A45988C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66e4acab2a45988c(regime);
                    bencher.iter(|| rust_66e4acab2a45988c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66E4ACAB2A45988C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66e4acab2a45988c(regime);
                    bencher.iter(|| reference_66e4acab2a45988c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6659E877FB2D1492.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6659e877fb2d1492(regime);
                    bencher.iter(|| native_6659e877fb2d1492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6659E877FB2D1492.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6659e877fb2d1492(regime);
                    bencher.iter(|| rust_6659e877fb2d1492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6659E877FB2D1492.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6659e877fb2d1492(regime);
                    bencher.iter(|| reference_6659e877fb2d1492(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECD43EA7275DB2E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecd43ea7275db2e6(regime);
                    bencher.iter(|| native_ecd43ea7275db2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECD43EA7275DB2E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecd43ea7275db2e6(regime);
                    bencher.iter(|| rust_ecd43ea7275db2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECD43EA7275DB2E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecd43ea7275db2e6(regime);
                    bencher.iter(|| reference_ecd43ea7275db2e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_200679E1BB24850B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_200679e1bb24850b(regime);
                    bencher.iter(|| native_200679e1bb24850b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_200679E1BB24850B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_200679e1bb24850b(regime);
                    bencher.iter(|| rust_200679e1bb24850b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_200679E1BB24850B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_200679e1bb24850b(regime);
                    bencher.iter(|| reference_200679e1bb24850b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22191F4EF756BE94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22191f4ef756be94(regime);
                    bencher.iter(|| native_22191f4ef756be94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22191F4EF756BE94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22191f4ef756be94(regime);
                    bencher.iter(|| rust_22191f4ef756be94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22191F4EF756BE94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22191f4ef756be94(regime);
                    bencher.iter(|| reference_22191f4ef756be94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C90C5D163949E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c90c5d163949e07(regime);
                    bencher.iter(|| native_5c90c5d163949e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C90C5D163949E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c90c5d163949e07(regime);
                    bencher.iter(|| rust_5c90c5d163949e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C90C5D163949E07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c90c5d163949e07(regime);
                    bencher.iter(|| reference_5c90c5d163949e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F23D6885B4ED1355.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f23d6885b4ed1355(regime);
                    bencher.iter(|| native_f23d6885b4ed1355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F23D6885B4ED1355.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f23d6885b4ed1355(regime);
                    bencher.iter(|| rust_f23d6885b4ed1355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F23D6885B4ED1355.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f23d6885b4ed1355(regime);
                    bencher.iter(|| reference_f23d6885b4ed1355(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C994DA2B9FA9CA04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c994da2b9fa9ca04(regime);
                    bencher.iter(|| native_c994da2b9fa9ca04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C994DA2B9FA9CA04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c994da2b9fa9ca04(regime);
                    bencher.iter(|| rust_c994da2b9fa9ca04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C994DA2B9FA9CA04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c994da2b9fa9ca04(regime);
                    bencher.iter(|| reference_c994da2b9fa9ca04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B380BA5DEA5D9387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b380ba5dea5d9387(regime);
                    bencher.iter(|| native_b380ba5dea5d9387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B380BA5DEA5D9387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b380ba5dea5d9387(regime);
                    bencher.iter(|| rust_b380ba5dea5d9387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B380BA5DEA5D9387.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b380ba5dea5d9387(regime);
                    bencher.iter(|| reference_b380ba5dea5d9387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A3F4E4DED0A468F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a3f4e4ded0a468f(regime);
                    bencher.iter(|| native_0a3f4e4ded0a468f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A3F4E4DED0A468F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a3f4e4ded0a468f(regime);
                    bencher.iter(|| rust_0a3f4e4ded0a468f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A3F4E4DED0A468F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a3f4e4ded0a468f(regime);
                    bencher.iter(|| reference_0a3f4e4ded0a468f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1ED34A3BD422824A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ed34a3bd422824a(regime);
                    bencher.iter(|| native_1ed34a3bd422824a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1ED34A3BD422824A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ed34a3bd422824a(regime);
                    bencher.iter(|| rust_1ed34a3bd422824a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ED34A3BD422824A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ed34a3bd422824a(regime);
                    bencher.iter(|| reference_1ed34a3bd422824a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E31D602152FDF82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e31d602152fdf82(regime);
                    bencher.iter(|| native_2e31d602152fdf82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E31D602152FDF82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e31d602152fdf82(regime);
                    bencher.iter(|| rust_2e31d602152fdf82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E31D602152FDF82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e31d602152fdf82(regime);
                    bencher.iter(|| reference_2e31d602152fdf82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77E78F6409977EE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77e78f6409977ee6(regime);
                    bencher.iter(|| native_77e78f6409977ee6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77E78F6409977EE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77e78f6409977ee6(regime);
                    bencher.iter(|| rust_77e78f6409977ee6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77E78F6409977EE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77e78f6409977ee6(regime);
                    bencher.iter(|| reference_77e78f6409977ee6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CC114F0D350CD48E , REFERENCE_CC114F0D350CD48E , RUST_B4465424A5047E72 , REFERENCE_B4465424A5047E72 , NATIVE_48699298A1A397D1 , RUST_48699298A1A397D1 , REFERENCE_48699298A1A397D1 , NATIVE_30CB32BC239DC818 , RUST_30CB32BC239DC818 , REFERENCE_30CB32BC239DC818 , NATIVE_81F505B5165B1DD5 , RUST_81F505B5165B1DD5 , REFERENCE_81F505B5165B1DD5 , RUST_0D5AB95B268083F2 , REFERENCE_0D5AB95B268083F2 , NATIVE_323E356C24495D41 , RUST_323E356C24495D41 , REFERENCE_323E356C24495D41 , NATIVE_47150CCA2811058D , RUST_47150CCA2811058D , REFERENCE_47150CCA2811058D , RUST_631A2AB027A40D9E , REFERENCE_631A2AB027A40D9E , RUST_7A7318EE0CF41E02 , REFERENCE_7A7318EE0CF41E02 , NATIVE_7F88042B9DC95F64 , RUST_7F88042B9DC95F64 , REFERENCE_7F88042B9DC95F64 , RUST_A7DCEB30ED59D694 , REFERENCE_A7DCEB30ED59D694 , NATIVE_AD4703E4E6576A24 , RUST_AD4703E4E6576A24 , REFERENCE_AD4703E4E6576A24 , NATIVE_B575B68C7905801A , RUST_B575B68C7905801A , REFERENCE_B575B68C7905801A , NATIVE_E94B0C6CE004CE73 , RUST_E94B0C6CE004CE73 , REFERENCE_E94B0C6CE004CE73 , RUST_FFCAEB3F54EDE8C6 , REFERENCE_FFCAEB3F54EDE8C6 , NATIVE_2BB471DA139ACD7B , RUST_2BB471DA139ACD7B , REFERENCE_2BB471DA139ACD7B , NATIVE_68FE18529A8B9CC8 , RUST_68FE18529A8B9CC8 , REFERENCE_68FE18529A8B9CC8 , NATIVE_AF5B8357449EB610 , RUST_AF5B8357449EB610 , REFERENCE_AF5B8357449EB610 , NATIVE_66E4ACAB2A45988C , RUST_66E4ACAB2A45988C , REFERENCE_66E4ACAB2A45988C , NATIVE_6659E877FB2D1492 , RUST_6659E877FB2D1492 , REFERENCE_6659E877FB2D1492 , NATIVE_ECD43EA7275DB2E6 , RUST_ECD43EA7275DB2E6 , REFERENCE_ECD43EA7275DB2E6 , NATIVE_200679E1BB24850B , RUST_200679E1BB24850B , REFERENCE_200679E1BB24850B , NATIVE_22191F4EF756BE94 , RUST_22191F4EF756BE94 , REFERENCE_22191F4EF756BE94 , NATIVE_5C90C5D163949E07 , RUST_5C90C5D163949E07 , REFERENCE_5C90C5D163949E07 , NATIVE_F23D6885B4ED1355 , RUST_F23D6885B4ED1355 , REFERENCE_F23D6885B4ED1355 , NATIVE_C994DA2B9FA9CA04 , RUST_C994DA2B9FA9CA04 , REFERENCE_C994DA2B9FA9CA04 , NATIVE_B380BA5DEA5D9387 , RUST_B380BA5DEA5D9387 , REFERENCE_B380BA5DEA5D9387 , NATIVE_0A3F4E4DED0A468F , RUST_0A3F4E4DED0A468F , REFERENCE_0A3F4E4DED0A468F , NATIVE_1ED34A3BD422824A , RUST_1ED34A3BD422824A , REFERENCE_1ED34A3BD422824A , NATIVE_2E31D602152FDF82 , RUST_2E31D602152FDF82 , REFERENCE_2E31D602152FDF82 , NATIVE_77E78F6409977EE6 , RUST_77E78F6409977EE6 , REFERENCE_77E78F6409977EE6] , } , } ,);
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
