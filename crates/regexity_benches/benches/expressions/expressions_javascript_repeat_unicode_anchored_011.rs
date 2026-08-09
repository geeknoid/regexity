//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_011";
regexity::regex!(
    Native0,
    "^style\\s*=\\s*\\\"([^\\\"]+)\\\"",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^style\\s*=\\s*\\\"([^\\\"]+)\\\"", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^style\\s*=\\s*\\'([^\\']+)\\'",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^style\\s*=\\s*\\'([^\\']+)\\'", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^return\\s*\\(\\s*\\)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^return\\s*\\(\\s*\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^<number>\\s*\\|\\s*<percentage>$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^<number>\\s*\\|\\s*<percentage>$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^diff --git a\\/.*\\.DS_Store b\\/.*\\.DS_Store[\\s\\S]*$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^diff --git a\\/.*\\.DS_Store b\\/.*\\.DS_Store[\\s\\S]*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^<\\s*\\/\\s*\\/\\s*>$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^<\\s*\\/\\s*\\/\\s*>$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\/\\/\\s*#(end)?region[^\\n]*\\n",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\/\\/\\s*#(end)?region[^\\n]*\\n", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\/unc\\/(\\.dot\\/)?(.*)$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\/unc\\/(\\.dot\\/)?(.*)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\/\\/(\\.\\/)?(.*)$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\/\\/(\\.\\/)?(.*)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\\\[\\s\\S]?", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\\\[\\s\\S]?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^Unexpected token '?(.)'?(,)? ",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^Unexpected token '?(.)'?(,)? ", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\/\\*\\*?\\s*", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\/\\*\\*?\\s*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^<\\/?[^\\s>/]*", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^<\\/?[^\\s>/]*", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^Error:?\\s*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^Error:?\\s*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^Error:?\\s*\\n", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^Error:?\\s*\\n", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^## (?:<small>)?\\[([^\\]]+)\\]",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^## (?:<small>)?\\[([^\\]]+)\\]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^---\\r?\\n([\\s\\S]*?)\\r?\\n---",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^---\\r?\\n([\\s\\S]*?)\\r?\\n---", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^#!\\/(?:usr\\/)?bin\\/env\\s+(\\S+)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^#!\\/(?:usr\\/)?bin\\/env\\s+(\\S+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^https?:\\/\\/[^/]+", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^https?:\\/\\/[^/]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^https?:\\/\\/[^/]+\\/.+\\/-\\/[^/]+-\\d",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^https?:\\/\\/[^/]+\\/.+\\/-\\/[^/]+-\\d",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\"\\s\\+*\\s*(.*)\\s*\\+\\s*\"$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\"\\s\\+*\\s*(.*)\\s*\\+\\s*\"$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\"\\s\\+*.*\\+\\s*\"$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\"\\s\\+*.*\\+\\s*\"$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\b([A-Za-z_]\\w*)\\b", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\b([A-Za-z_]\\w*)\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\b(\\w+)=([\\w:.%+-]+)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\b(\\w+)=([\\w:.%+-]+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\b(\\w+)\\$\\d+\\b", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\b(\\w+)\\$\\d+\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\b(\\S*)__AstroComponent_", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\b(\\S*)__AstroComponent_", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\b\\d{2,}\\b", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\b\\d{2,}\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\b[\\d,.]+[bkmBKM]+\\b", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\b[\\d,.]+[bkmBKM]+\\b", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\b[\\d,.]+[hmsp]+\\b", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\b[\\d,.]+[hmsp]+\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\b\\d+[hmsp]+\\b", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\b\\d+[hmsp]+\\b", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\b\\d{2,}\\.\\d+\\b", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\b\\d{2,}\\.\\d+\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\b\\d+,\\d+\\b", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\b\\d+,\\d+\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12859usize,
        id: "24a4800c7de48f5d",
        pattern: "^style\\s*=\\s*\\\"([^\\\"]+)\\\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 12860usize,
        id: "cf7ec1d642db1d60",
        pattern: "^style\\s*=\\s*\\'([^\\']+)\\'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 12832usize,
        id: "81b16fd70d2d1fb2",
        pattern: "^return\\s*\\(\\s*\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/indent-legacy.js",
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
        index: 10597usize,
        id: "5f5b3dfa66afd80c",
        pattern: "^<number>\\s*\\|\\s*<percentage>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 12474usize,
        id: "bba805e822c5ea83",
        pattern: "^diff --git a\\/.*\\.DS_Store b\\/.*\\.DS_Store[\\s\\S]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/patching/commands/src/patchCommit.ts",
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
        index: 10595usize,
        id: "558481059178209a",
        pattern: "^<\\s*\\/\\s*\\/\\s*>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/print-preprocess.js",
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
        index: 11835usize,
        id: "98a41acab77b2658",
        pattern: "^\\/\\/\\s*#(end)?region[^\\n]*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/build-plugins/load-cli-help.ts",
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
        index: 11845usize,
        id: "17f56203ed0733d2",
        pattern: "^\\/unc\\/(\\.dot\\/)?(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 11831usize,
        id: "b5b0e1a0875a2229",
        pattern: "^\\/\\/(\\.\\/)?(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 11938usize,
        id: "77ef74013082ba72",
        pattern: "^\\\\[\\s\\S]?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10875usize,
        id: "890dc2681066c42e",
        pattern: "^Unexpected token '?(.)'?(,)? ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/JSONParseError.js",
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
        index: 11829usize,
        id: "82bd800e0a2894ae",
        pattern: "^\\/\\*\\*?\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 10582usize,
        id: "aa27ce0c80486a1b",
        pattern: "^<\\/?[^\\s>/]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 10714usize,
        id: "a34e595bb7af58b9",
        pattern: "^Error:?\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 10715usize,
        id: "2c858dd91e23537d",
        pattern: "^Error:?\\s*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-jasmine2/src/reporter.ts",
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
        index: 8660usize,
        id: "ce447b52ae87584e",
        pattern: "^## (?:<small>)?\\[([^\\]]+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/scripts/mergeChangelog.ts",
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
        index: 10317usize,
        id: "3d8eaa95ef0a4f37",
        pattern: "^---\\r?\\n([\\s\\S]*?)\\r?\\n---",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/rolldown-plugin-astro-frontmatter.ts",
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
        index: 8657usize,
        id: "1c909e2b7e2223e0",
        pattern: "^#!\\/(?:usr\\/)?bin\\/env\\s+(\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/get-interpreter.js",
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
        index: 12661usize,
        id: "ca57fcccc02073af",
        pattern: "^https?:\\/\\/[^/]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/utils/headers.ts",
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
        index: 12664usize,
        id: "ea423d53825b98ff",
        pattern: "^https?:\\/\\/[^/]+\\/.+\\/-\\/[^/]+-\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/install-scripts.js",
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
        index: 8631usize,
        id: "601cd61c09b30ba2",
        pattern: "^\"\\s\\+*\\s*(.*)\\s*\\+\\s*\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 8630usize,
        id: "f32d22a605e16be3",
        pattern: "^\"\\s\\+*.*\\+\\s*\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 7652usize,
        id: "acdb5a88f267c540",
        pattern: "\\b([A-Za-z_]\\w*)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 7662usize,
        id: "d8993dcb39390969",
        pattern: "\\b(\\w+)=([\\w:.%+-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 7663usize,
        id: "58474ef6a61890df",
        pattern: "\\b(\\w+)\\$\\d+\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 7658usize,
        id: "cda494c4f9415826",
        pattern: "\\b(\\S*)__AstroComponent_",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/core/utils.ts",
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
        index: 7854usize,
        id: "6f3213591a719b2f",
        pattern: "\\b\\d{2,}\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7830usize,
        id: "59e284a61c3dabe9",
        pattern: "\\b[\\d,.]+[bkmBKM]+\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7831usize,
        id: "a9c5121e72be4e55",
        pattern: "\\b[\\d,.]+[hmsp]+\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7846usize,
        id: "bbfbe6a04c788053",
        pattern: "\\b\\d+[hmsp]+\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7853usize,
        id: "7bde91c788d1a4da",
        pattern: "\\b\\d{2,}\\.\\d+\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7845usize,
        id: "a60a45ff9f11234b",
        pattern: "\\b\\d+,\\d+\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
    fn setup_native_24a4800c7de48f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24A4800C7DE48F5D,
        GROUP_NAME,
        "count_javascript_style_s_s_24a4800c7de48f5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24a4800c7de48f5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24a4800c7de48f5d)]
    fn native_24a4800c7de48f5d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24a4800c7de48f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24a4800c7de48f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24A4800C7DE48F5D,
        GROUP_NAME,
        "count_rust_style_s_s_24a4800c7de48f5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24a4800c7de48f5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24a4800c7de48f5d)]
    fn rust_24a4800c7de48f5d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24a4800c7de48f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24a4800c7de48f5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24A4800C7DE48F5D,
        GROUP_NAME,
        "count_rust_style_s_s_24a4800c7de48f5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24a4800c7de48f5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24a4800c7de48f5d)]
    fn reference_24a4800c7de48f5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24a4800c7de48f5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf7ec1d642db1d60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF7EC1D642DB1D60,
        GROUP_NAME,
        "count_javascript_style_s_s_cf7ec1d642db1d60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf7ec1d642db1d60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf7ec1d642db1d60)]
    fn native_cf7ec1d642db1d60(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf7ec1d642db1d60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf7ec1d642db1d60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF7EC1D642DB1D60,
        GROUP_NAME,
        "count_rust_style_s_s_cf7ec1d642db1d60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf7ec1d642db1d60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf7ec1d642db1d60)]
    fn rust_cf7ec1d642db1d60(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf7ec1d642db1d60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf7ec1d642db1d60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF7EC1D642DB1D60,
        GROUP_NAME,
        "count_rust_style_s_s_cf7ec1d642db1d60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf7ec1d642db1d60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf7ec1d642db1d60)]
    fn reference_cf7ec1d642db1d60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf7ec1d642db1d60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81b16fd70d2d1fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81B16FD70D2D1FB2,
        GROUP_NAME,
        "count_javascript_return_s_s_81b16fd70d2d1fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81b16fd70d2d1fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81b16fd70d2d1fb2)]
    fn native_81b16fd70d2d1fb2(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81b16fd70d2d1fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81b16fd70d2d1fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81B16FD70D2D1FB2,
        GROUP_NAME,
        "count_rust_return_s_s_81b16fd70d2d1fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81b16fd70d2d1fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81b16fd70d2d1fb2)]
    fn rust_81b16fd70d2d1fb2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81b16fd70d2d1fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81b16fd70d2d1fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81B16FD70D2D1FB2,
        GROUP_NAME,
        "count_rust_return_s_s_81b16fd70d2d1fb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81b16fd70d2d1fb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81b16fd70d2d1fb2)]
    fn reference_81b16fd70d2d1fb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81b16fd70d2d1fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f5b3dfa66afd80c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F5B3DFA66AFD80C,
        GROUP_NAME,
        "count_javascript_number_s_s_percentage_5f5b3dfa66afd80c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f5b3dfa66afd80c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f5b3dfa66afd80c)]
    fn native_5f5b3dfa66afd80c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f5b3dfa66afd80c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f5b3dfa66afd80c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F5B3DFA66AFD80C,
        GROUP_NAME,
        "count_rust_number_s_s_percentage_5f5b3dfa66afd80c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f5b3dfa66afd80c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f5b3dfa66afd80c)]
    fn rust_5f5b3dfa66afd80c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f5b3dfa66afd80c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f5b3dfa66afd80c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F5B3DFA66AFD80C,
        GROUP_NAME,
        "count_rust_number_s_s_percentage_5f5b3dfa66afd80c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f5b3dfa66afd80c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f5b3dfa66afd80c)]
    fn reference_5f5b3dfa66afd80c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f5b3dfa66afd80c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bba805e822c5ea83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBA805E822C5EA83,
        GROUP_NAME,
        "count_javascript_diff_git_a_ds_bba805e822c5ea83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::space_run(args = (8usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::alternating(args = (10usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bba805e822c5ea83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bba805e822c5ea83)]
    fn native_bba805e822c5ea83(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bba805e822c5ea83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bba805e822c5ea83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBA805E822C5EA83,
        GROUP_NAME,
        "count_rust_diff_git_a_ds_bba805e822c5ea83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bba805e822c5ea83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bba805e822c5ea83)]
    fn rust_bba805e822c5ea83(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bba805e822c5ea83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bba805e822c5ea83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBA805E822C5EA83,
        GROUP_NAME,
        "count_rust_diff_git_a_ds_bba805e822c5ea83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bba805e822c5ea83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bba805e822c5ea83)]
    fn reference_bba805e822c5ea83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bba805e822c5ea83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_558481059178209a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_558481059178209A,
        GROUP_NAME,
        "count_javascript_s_s_s_558481059178209a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_558481059178209a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_558481059178209a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_558481059178209a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_558481059178209a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_558481059178209a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_558481059178209a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_558481059178209a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_558481059178209a)]
    #[bench::space_run(args = (8usize), setup = setup_native_558481059178209a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_558481059178209a)]
    #[bench::alternating(args = (10usize), setup = setup_native_558481059178209a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_558481059178209a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_558481059178209a)]
    fn native_558481059178209a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_558481059178209a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_558481059178209a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_558481059178209A, GROUP_NAME, "count_rust_s_s_s_558481059178209a")]
    #[bench::empty(args = (0usize), setup = setup_rust_558481059178209a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_558481059178209a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_558481059178209a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_558481059178209a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_558481059178209a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_558481059178209a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_558481059178209a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_558481059178209a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_558481059178209a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_558481059178209a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_558481059178209a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_558481059178209a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_558481059178209a)]
    fn rust_558481059178209a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_558481059178209a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_558481059178209a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_558481059178209A,
        GROUP_NAME,
        "count_rust_s_s_s_558481059178209a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_558481059178209a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_558481059178209a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_558481059178209a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_558481059178209a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_558481059178209a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_558481059178209a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_558481059178209a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_558481059178209a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_558481059178209a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_558481059178209a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_558481059178209a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_558481059178209a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_558481059178209a)]
    fn reference_558481059178209a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_558481059178209a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98a41acab77b2658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98A41ACAB77B2658,
        GROUP_NAME,
        "count_javascript_s_end_region_n_98a41acab77b2658"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98a41acab77b2658)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98a41acab77b2658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98a41acab77b2658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98a41acab77b2658)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98a41acab77b2658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98a41acab77b2658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98a41acab77b2658)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98a41acab77b2658)]
    #[bench::space_run(args = (8usize), setup = setup_native_98a41acab77b2658)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98a41acab77b2658)]
    #[bench::alternating(args = (10usize), setup = setup_native_98a41acab77b2658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98a41acab77b2658)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98a41acab77b2658)]
    fn native_98a41acab77b2658(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98a41acab77b2658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a41acab77b2658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A41ACAB77B2658,
        GROUP_NAME,
        "count_rust_s_end_region_n_98a41acab77b2658"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a41acab77b2658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a41acab77b2658)]
    fn rust_98a41acab77b2658(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a41acab77b2658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a41acab77b2658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A41ACAB77B2658,
        GROUP_NAME,
        "count_rust_s_end_region_n_98a41acab77b2658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a41acab77b2658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a41acab77b2658)]
    fn reference_98a41acab77b2658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a41acab77b2658"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17f56203ed0733d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17F56203ED0733D2,
        GROUP_NAME,
        "count_javascript_unc_dot_17f56203ed0733d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17f56203ed0733d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17f56203ed0733d2)]
    fn native_17f56203ed0733d2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17f56203ed0733d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17f56203ed0733d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17F56203ED0733D2,
        GROUP_NAME,
        "count_rust_unc_dot_17f56203ed0733d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17f56203ed0733d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17f56203ed0733d2)]
    fn rust_17f56203ed0733d2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17f56203ed0733d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17f56203ed0733d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17F56203ED0733D2,
        GROUP_NAME,
        "count_rust_unc_dot_17f56203ed0733d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17f56203ed0733d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17f56203ed0733d2)]
    fn reference_17f56203ed0733d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17f56203ed0733d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5b0e1a0875a2229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5B0E1A0875A2229,
        GROUP_NAME,
        "count_javascript_pattern_b5b0e1a0875a2229"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5b0e1a0875a2229)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5b0e1a0875a2229)]
    fn native_b5b0e1a0875a2229(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5b0e1a0875a2229"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5b0e1a0875a2229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5B0E1A0875A2229,
        GROUP_NAME,
        "count_rust_pattern_b5b0e1a0875a2229"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5b0e1a0875a2229)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5b0e1a0875a2229)]
    fn rust_b5b0e1a0875a2229(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5b0e1a0875a2229"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5b0e1a0875a2229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5B0E1A0875A2229,
        GROUP_NAME,
        "count_rust_pattern_b5b0e1a0875a2229"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5b0e1a0875a2229)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5b0e1a0875a2229)]
    fn reference_b5b0e1a0875a2229(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5b0e1a0875a2229"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77ef74013082ba72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77EF74013082BA72,
        GROUP_NAME,
        "count_javascript_s_s_77ef74013082ba72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77ef74013082ba72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77ef74013082ba72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77ef74013082ba72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77ef74013082ba72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77ef74013082ba72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77ef74013082ba72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77ef74013082ba72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77ef74013082ba72)]
    #[bench::space_run(args = (8usize), setup = setup_native_77ef74013082ba72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77ef74013082ba72)]
    #[bench::alternating(args = (10usize), setup = setup_native_77ef74013082ba72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77ef74013082ba72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77ef74013082ba72)]
    fn native_77ef74013082ba72(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77ef74013082ba72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77ef74013082ba72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77EF74013082BA72, GROUP_NAME, "count_rust_s_s_77ef74013082ba72")]
    #[bench::empty(args = (0usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77ef74013082ba72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77ef74013082ba72)]
    fn rust_77ef74013082ba72(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77ef74013082ba72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77ef74013082ba72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77EF74013082BA72,
        GROUP_NAME,
        "count_rust_s_s_77ef74013082ba72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77ef74013082ba72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77ef74013082ba72)]
    fn reference_77ef74013082ba72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77ef74013082ba72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_890dc2681066c42e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_890DC2681066C42E,
        GROUP_NAME,
        "count_javascript_unexpected_token_890dc2681066c42e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_890dc2681066c42e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_890dc2681066c42e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_890dc2681066c42e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_890dc2681066c42e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_890dc2681066c42e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_890dc2681066c42e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_890dc2681066c42e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_890dc2681066c42e)]
    #[bench::space_run(args = (8usize), setup = setup_native_890dc2681066c42e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_890dc2681066c42e)]
    #[bench::alternating(args = (10usize), setup = setup_native_890dc2681066c42e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_890dc2681066c42e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_890dc2681066c42e)]
    fn native_890dc2681066c42e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_890dc2681066c42e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_890dc2681066c42e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_890DC2681066C42E,
        GROUP_NAME,
        "count_rust_unexpected_token_890dc2681066c42e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_890dc2681066c42e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_890dc2681066c42e)]
    fn rust_890dc2681066c42e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_890dc2681066c42e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_890dc2681066c42e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_890DC2681066C42E,
        GROUP_NAME,
        "count_rust_unexpected_token_890dc2681066c42e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_890dc2681066c42e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_890dc2681066c42e)]
    fn reference_890dc2681066c42e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_890dc2681066c42e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82bd800e0a2894ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82BD800E0A2894AE,
        GROUP_NAME,
        "count_javascript_s_82bd800e0a2894ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82bd800e0a2894ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82bd800e0a2894ae)]
    fn native_82bd800e0a2894ae(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82bd800e0a2894ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82bd800e0a2894ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_82BD800E0A2894AE, GROUP_NAME, "count_rust_s_82bd800e0a2894ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82bd800e0a2894ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82bd800e0a2894ae)]
    fn rust_82bd800e0a2894ae(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82bd800e0a2894ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82bd800e0a2894ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82BD800E0A2894AE,
        GROUP_NAME,
        "count_rust_s_82bd800e0a2894ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82bd800e0a2894ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82bd800e0a2894ae)]
    fn reference_82bd800e0a2894ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82bd800e0a2894ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa27ce0c80486a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA27CE0C80486A1B,
        GROUP_NAME,
        "count_javascript_s_aa27ce0c80486a1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa27ce0c80486a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa27ce0c80486a1b)]
    fn native_aa27ce0c80486a1b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa27ce0c80486a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa27ce0c80486a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA27CE0C80486A1B, GROUP_NAME, "count_rust_s_aa27ce0c80486a1b")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa27ce0c80486a1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa27ce0c80486a1b)]
    fn rust_aa27ce0c80486a1b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa27ce0c80486a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa27ce0c80486a1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA27CE0C80486A1B,
        GROUP_NAME,
        "count_rust_s_aa27ce0c80486a1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa27ce0c80486a1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa27ce0c80486a1b)]
    fn reference_aa27ce0c80486a1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa27ce0c80486a1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a34e595bb7af58b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A34E595BB7AF58B9,
        GROUP_NAME,
        "count_javascript_error_s_a34e595bb7af58b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a34e595bb7af58b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a34e595bb7af58b9)]
    fn native_a34e595bb7af58b9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a34e595bb7af58b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a34e595bb7af58b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A34E595BB7AF58B9,
        GROUP_NAME,
        "count_rust_error_s_a34e595bb7af58b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a34e595bb7af58b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a34e595bb7af58b9)]
    fn rust_a34e595bb7af58b9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a34e595bb7af58b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a34e595bb7af58b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A34E595BB7AF58B9,
        GROUP_NAME,
        "count_rust_error_s_a34e595bb7af58b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a34e595bb7af58b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a34e595bb7af58b9)]
    fn reference_a34e595bb7af58b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a34e595bb7af58b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c858dd91e23537d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C858DD91E23537D,
        GROUP_NAME,
        "count_javascript_error_s_n_2c858dd91e23537d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c858dd91e23537d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c858dd91e23537d)]
    fn native_2c858dd91e23537d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c858dd91e23537d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c858dd91e23537d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C858DD91E23537D,
        GROUP_NAME,
        "count_rust_error_s_n_2c858dd91e23537d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c858dd91e23537d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c858dd91e23537d)]
    fn rust_2c858dd91e23537d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c858dd91e23537d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c858dd91e23537d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C858DD91E23537D,
        GROUP_NAME,
        "count_rust_error_s_n_2c858dd91e23537d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c858dd91e23537d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c858dd91e23537d)]
    fn reference_2c858dd91e23537d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c858dd91e23537d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce447b52ae87584e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CE447B52AE87584E, GROUP_NAME, "count_rust_small_ce447b52ae87584e")]
    #[bench::empty(args = (0usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce447b52ae87584e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce447b52ae87584e)]
    fn rust_ce447b52ae87584e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce447b52ae87584e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce447b52ae87584e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE447B52AE87584E,
        GROUP_NAME,
        "count_rust_small_ce447b52ae87584e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce447b52ae87584e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce447b52ae87584e)]
    fn reference_ce447b52ae87584e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce447b52ae87584e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d8eaa95ef0a4f37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D8EAA95EF0A4F37,
        GROUP_NAME,
        "count_javascript_r_n_s_s_3d8eaa95ef0a4f37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d8eaa95ef0a4f37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d8eaa95ef0a4f37)]
    fn native_3d8eaa95ef0a4f37(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d8eaa95ef0a4f37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d8eaa95ef0a4f37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D8EAA95EF0A4F37,
        GROUP_NAME,
        "count_rust_r_n_s_s_3d8eaa95ef0a4f37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d8eaa95ef0a4f37)]
    fn rust_3d8eaa95ef0a4f37(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d8eaa95ef0a4f37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d8eaa95ef0a4f37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D8EAA95EF0A4F37,
        GROUP_NAME,
        "count_rust_r_n_s_s_3d8eaa95ef0a4f37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d8eaa95ef0a4f37)]
    fn reference_3d8eaa95ef0a4f37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d8eaa95ef0a4f37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c909e2b7e2223e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C909E2B7E2223E0,
        GROUP_NAME,
        "count_javascript_usr_bin_env_s_1c909e2b7e2223e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c909e2b7e2223e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c909e2b7e2223e0)]
    fn native_1c909e2b7e2223e0(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c909e2b7e2223e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c909e2b7e2223e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C909E2B7E2223E0,
        GROUP_NAME,
        "count_rust_usr_bin_env_s_1c909e2b7e2223e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c909e2b7e2223e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c909e2b7e2223e0)]
    fn rust_1c909e2b7e2223e0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c909e2b7e2223e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c909e2b7e2223e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C909E2B7E2223E0,
        GROUP_NAME,
        "count_rust_usr_bin_env_s_1c909e2b7e2223e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c909e2b7e2223e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c909e2b7e2223e0)]
    fn reference_1c909e2b7e2223e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c909e2b7e2223e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca57fcccc02073af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CA57FCCCC02073AF, GROUP_NAME, "count_rust_https_ca57fcccc02073af")]
    #[bench::empty(args = (0usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca57fcccc02073af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca57fcccc02073af)]
    fn rust_ca57fcccc02073af(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca57fcccc02073af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca57fcccc02073af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA57FCCCC02073AF,
        GROUP_NAME,
        "count_rust_https_ca57fcccc02073af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca57fcccc02073af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca57fcccc02073af)]
    fn reference_ca57fcccc02073af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca57fcccc02073af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea423d53825b98ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA423D53825B98FF,
        GROUP_NAME,
        "count_javascript_https_d_ea423d53825b98ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea423d53825b98ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea423d53825b98ff)]
    fn native_ea423d53825b98ff(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea423d53825b98ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea423d53825b98ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA423D53825B98FF,
        GROUP_NAME,
        "count_rust_https_d_ea423d53825b98ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea423d53825b98ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea423d53825b98ff)]
    fn rust_ea423d53825b98ff(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea423d53825b98ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea423d53825b98ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA423D53825B98FF,
        GROUP_NAME,
        "count_rust_https_d_ea423d53825b98ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea423d53825b98ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea423d53825b98ff)]
    fn reference_ea423d53825b98ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea423d53825b98ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_601cd61c09b30ba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_601CD61C09B30BA2,
        GROUP_NAME,
        "count_javascript_s_s_s_s_601cd61c09b30ba2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::space_run(args = (8usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::alternating(args = (10usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_601cd61c09b30ba2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_601cd61c09b30ba2)]
    fn native_601cd61c09b30ba2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_601cd61c09b30ba2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_601cd61c09b30ba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_601CD61C09B30BA2,
        GROUP_NAME,
        "count_rust_s_s_s_s_601cd61c09b30ba2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_601cd61c09b30ba2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_601cd61c09b30ba2)]
    fn rust_601cd61c09b30ba2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_601cd61c09b30ba2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_601cd61c09b30ba2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_601CD61C09B30BA2,
        GROUP_NAME,
        "count_rust_s_s_s_s_601cd61c09b30ba2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_601cd61c09b30ba2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_601cd61c09b30ba2)]
    fn reference_601cd61c09b30ba2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_601cd61c09b30ba2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f32d22a605e16be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F32D22A605E16BE3,
        GROUP_NAME,
        "count_javascript_s_s_f32d22a605e16be3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f32d22a605e16be3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f32d22a605e16be3)]
    fn native_f32d22a605e16be3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f32d22a605e16be3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f32d22a605e16be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F32D22A605E16BE3, GROUP_NAME, "count_rust_s_s_f32d22a605e16be3")]
    #[bench::empty(args = (0usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f32d22a605e16be3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f32d22a605e16be3)]
    fn rust_f32d22a605e16be3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f32d22a605e16be3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f32d22a605e16be3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F32D22A605E16BE3,
        GROUP_NAME,
        "count_rust_s_s_f32d22a605e16be3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f32d22a605e16be3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f32d22a605e16be3)]
    fn reference_f32d22a605e16be3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f32d22a605e16be3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acdb5a88f267c540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACDB5A88F267C540,
        GROUP_NAME,
        "count_javascript_b_a_za_z_acdb5a88f267c540"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::space_run(args = (8usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::alternating(args = (10usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acdb5a88f267c540)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acdb5a88f267c540)]
    fn native_acdb5a88f267c540(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acdb5a88f267c540"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acdb5a88f267c540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACDB5A88F267C540,
        GROUP_NAME,
        "count_rust_b_a_za_z_acdb5a88f267c540"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acdb5a88f267c540)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acdb5a88f267c540)]
    fn rust_acdb5a88f267c540(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acdb5a88f267c540"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acdb5a88f267c540(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACDB5A88F267C540,
        GROUP_NAME,
        "count_rust_b_a_za_z_acdb5a88f267c540"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acdb5a88f267c540)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acdb5a88f267c540)]
    fn reference_acdb5a88f267c540(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acdb5a88f267c540"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8993dcb39390969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8993DCB39390969,
        GROUP_NAME,
        "count_javascript_b_w_w_d8993dcb39390969"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8993dcb39390969)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8993dcb39390969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8993dcb39390969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8993dcb39390969)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8993dcb39390969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8993dcb39390969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8993dcb39390969)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8993dcb39390969)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8993dcb39390969)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8993dcb39390969)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8993dcb39390969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8993dcb39390969)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8993dcb39390969)]
    fn native_d8993dcb39390969(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8993dcb39390969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8993dcb39390969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8993DCB39390969, GROUP_NAME, "count_rust_b_w_w_d8993dcb39390969")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8993dcb39390969)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8993dcb39390969)]
    fn rust_d8993dcb39390969(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8993dcb39390969"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8993dcb39390969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8993DCB39390969,
        GROUP_NAME,
        "count_rust_b_w_w_d8993dcb39390969"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8993dcb39390969)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8993dcb39390969)]
    fn reference_d8993dcb39390969(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8993dcb39390969"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58474ef6a61890df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58474EF6A61890DF,
        GROUP_NAME,
        "count_javascript_b_w_d_b_58474ef6a61890df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58474ef6a61890df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58474ef6a61890df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58474ef6a61890df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58474ef6a61890df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58474ef6a61890df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58474ef6a61890df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58474ef6a61890df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58474ef6a61890df)]
    #[bench::space_run(args = (8usize), setup = setup_native_58474ef6a61890df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58474ef6a61890df)]
    #[bench::alternating(args = (10usize), setup = setup_native_58474ef6a61890df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58474ef6a61890df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58474ef6a61890df)]
    fn native_58474ef6a61890df(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58474ef6a61890df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58474ef6a61890df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58474EF6A61890DF,
        GROUP_NAME,
        "count_rust_b_w_d_b_58474ef6a61890df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58474ef6a61890df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58474ef6a61890df)]
    fn rust_58474ef6a61890df(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58474ef6a61890df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58474ef6a61890df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58474EF6A61890DF,
        GROUP_NAME,
        "count_rust_b_w_d_b_58474ef6a61890df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58474ef6a61890df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58474ef6a61890df)]
    fn reference_58474ef6a61890df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58474ef6a61890df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cda494c4f9415826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDA494C4F9415826,
        GROUP_NAME,
        "count_javascript_b_s_astrocomponent_cda494c4f9415826"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cda494c4f9415826)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cda494c4f9415826)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cda494c4f9415826)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cda494c4f9415826)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cda494c4f9415826)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cda494c4f9415826)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cda494c4f9415826)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cda494c4f9415826)]
    #[bench::space_run(args = (8usize), setup = setup_native_cda494c4f9415826)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cda494c4f9415826)]
    #[bench::alternating(args = (10usize), setup = setup_native_cda494c4f9415826)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cda494c4f9415826)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cda494c4f9415826)]
    fn native_cda494c4f9415826(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cda494c4f9415826"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cda494c4f9415826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDA494C4F9415826,
        GROUP_NAME,
        "count_rust_b_s_astrocomponent_cda494c4f9415826"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cda494c4f9415826)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cda494c4f9415826)]
    fn rust_cda494c4f9415826(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cda494c4f9415826"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cda494c4f9415826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDA494C4F9415826,
        GROUP_NAME,
        "count_rust_b_s_astrocomponent_cda494c4f9415826"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cda494c4f9415826)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cda494c4f9415826)]
    fn reference_cda494c4f9415826(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cda494c4f9415826"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f3213591a719b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F3213591A719B2F,
        GROUP_NAME,
        "count_javascript_b_d_2_b_6f3213591a719b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f3213591a719b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f3213591a719b2f)]
    fn native_6f3213591a719b2f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f3213591a719b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f3213591a719b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F3213591A719B2F,
        GROUP_NAME,
        "count_rust_b_d_2_b_6f3213591a719b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f3213591a719b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f3213591a719b2f)]
    fn rust_6f3213591a719b2f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f3213591a719b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f3213591a719b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F3213591A719B2F,
        GROUP_NAME,
        "count_rust_b_d_2_b_6f3213591a719b2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f3213591a719b2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f3213591a719b2f)]
    fn reference_6f3213591a719b2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f3213591a719b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59e284a61c3dabe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59E284A61C3DABE9,
        GROUP_NAME,
        "count_javascript_b_d_bkmbkm_b_59e284a61c3dabe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59e284a61c3dabe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59e284a61c3dabe9)]
    fn native_59e284a61c3dabe9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59e284a61c3dabe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59e284a61c3dabe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59E284A61C3DABE9,
        GROUP_NAME,
        "count_rust_b_d_bkmbkm_b_59e284a61c3dabe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59e284a61c3dabe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59e284a61c3dabe9)]
    fn rust_59e284a61c3dabe9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59e284a61c3dabe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59e284a61c3dabe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59E284A61C3DABE9,
        GROUP_NAME,
        "count_rust_b_d_bkmbkm_b_59e284a61c3dabe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59e284a61c3dabe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59e284a61c3dabe9)]
    fn reference_59e284a61c3dabe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59e284a61c3dabe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9c5121e72be4e55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9C5121E72BE4E55,
        GROUP_NAME,
        "count_javascript_b_d_hmsp_b_a9c5121e72be4e55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9c5121e72be4e55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9c5121e72be4e55)]
    fn native_a9c5121e72be4e55(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9c5121e72be4e55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9c5121e72be4e55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9C5121E72BE4E55,
        GROUP_NAME,
        "count_rust_b_d_hmsp_b_a9c5121e72be4e55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9c5121e72be4e55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9c5121e72be4e55)]
    fn rust_a9c5121e72be4e55(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9c5121e72be4e55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9c5121e72be4e55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9C5121E72BE4E55,
        GROUP_NAME,
        "count_rust_b_d_hmsp_b_a9c5121e72be4e55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9c5121e72be4e55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9c5121e72be4e55)]
    fn reference_a9c5121e72be4e55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9c5121e72be4e55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbfbe6a04c788053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBFBE6A04C788053,
        GROUP_NAME,
        "count_javascript_b_d_hmsp_b_bbfbe6a04c788053"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbfbe6a04c788053)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbfbe6a04c788053)]
    fn native_bbfbe6a04c788053(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbfbe6a04c788053"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbfbe6a04c788053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBFBE6A04C788053,
        GROUP_NAME,
        "count_rust_b_d_hmsp_b_bbfbe6a04c788053"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbfbe6a04c788053)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbfbe6a04c788053)]
    fn rust_bbfbe6a04c788053(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbfbe6a04c788053"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbfbe6a04c788053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBFBE6A04C788053,
        GROUP_NAME,
        "count_rust_b_d_hmsp_b_bbfbe6a04c788053"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbfbe6a04c788053)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbfbe6a04c788053)]
    fn reference_bbfbe6a04c788053(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbfbe6a04c788053"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bde91c788d1a4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BDE91C788D1A4DA,
        GROUP_NAME,
        "count_javascript_b_d_2_d_7bde91c788d1a4da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bde91c788d1a4da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bde91c788d1a4da)]
    fn native_7bde91c788d1a4da(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bde91c788d1a4da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bde91c788d1a4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BDE91C788D1A4DA,
        GROUP_NAME,
        "count_rust_b_d_2_d_7bde91c788d1a4da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bde91c788d1a4da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bde91c788d1a4da)]
    fn rust_7bde91c788d1a4da(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bde91c788d1a4da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bde91c788d1a4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BDE91C788D1A4DA,
        GROUP_NAME,
        "count_rust_b_d_2_d_7bde91c788d1a4da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bde91c788d1a4da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bde91c788d1a4da)]
    fn reference_7bde91c788d1a4da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bde91c788d1a4da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a60a45ff9f11234b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A60A45FF9F11234B,
        GROUP_NAME,
        "count_javascript_b_d_d_b_a60a45ff9f11234b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a60a45ff9f11234b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a60a45ff9f11234b)]
    fn native_a60a45ff9f11234b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a60a45ff9f11234b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a60a45ff9f11234b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A60A45FF9F11234B,
        GROUP_NAME,
        "count_rust_b_d_d_b_a60a45ff9f11234b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a60a45ff9f11234b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a60a45ff9f11234b)]
    fn rust_a60a45ff9f11234b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a60a45ff9f11234b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a60a45ff9f11234b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A60A45FF9F11234B,
        GROUP_NAME,
        "count_rust_b_d_d_b_a60a45ff9f11234b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a60a45ff9f11234b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a60a45ff9f11234b)]
    fn reference_a60a45ff9f11234b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a60a45ff9f11234b"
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
                criterion::BenchmarkId::new(NATIVE_24A4800C7DE48F5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24a4800c7de48f5d(regime);
                    bencher.iter(|| native_24a4800c7de48f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24A4800C7DE48F5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24a4800c7de48f5d(regime);
                    bencher.iter(|| rust_24a4800c7de48f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24A4800C7DE48F5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24a4800c7de48f5d(regime);
                    bencher.iter(|| reference_24a4800c7de48f5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF7EC1D642DB1D60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf7ec1d642db1d60(regime);
                    bencher.iter(|| native_cf7ec1d642db1d60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF7EC1D642DB1D60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf7ec1d642db1d60(regime);
                    bencher.iter(|| rust_cf7ec1d642db1d60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF7EC1D642DB1D60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf7ec1d642db1d60(regime);
                    bencher.iter(|| reference_cf7ec1d642db1d60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81B16FD70D2D1FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81b16fd70d2d1fb2(regime);
                    bencher.iter(|| native_81b16fd70d2d1fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81B16FD70D2D1FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81b16fd70d2d1fb2(regime);
                    bencher.iter(|| rust_81b16fd70d2d1fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81B16FD70D2D1FB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81b16fd70d2d1fb2(regime);
                    bencher.iter(|| reference_81b16fd70d2d1fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F5B3DFA66AFD80C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f5b3dfa66afd80c(regime);
                    bencher.iter(|| native_5f5b3dfa66afd80c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F5B3DFA66AFD80C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f5b3dfa66afd80c(regime);
                    bencher.iter(|| rust_5f5b3dfa66afd80c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F5B3DFA66AFD80C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f5b3dfa66afd80c(regime);
                    bencher.iter(|| reference_5f5b3dfa66afd80c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBA805E822C5EA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bba805e822c5ea83(regime);
                    bencher.iter(|| native_bba805e822c5ea83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBA805E822C5EA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bba805e822c5ea83(regime);
                    bencher.iter(|| rust_bba805e822c5ea83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBA805E822C5EA83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bba805e822c5ea83(regime);
                    bencher.iter(|| reference_bba805e822c5ea83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_558481059178209A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_558481059178209a(regime);
                    bencher.iter(|| native_558481059178209a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_558481059178209A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_558481059178209a(regime);
                    bencher.iter(|| rust_558481059178209a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_558481059178209A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_558481059178209a(regime);
                    bencher.iter(|| reference_558481059178209a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98A41ACAB77B2658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98a41acab77b2658(regime);
                    bencher.iter(|| native_98a41acab77b2658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A41ACAB77B2658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a41acab77b2658(regime);
                    bencher.iter(|| rust_98a41acab77b2658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A41ACAB77B2658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a41acab77b2658(regime);
                    bencher.iter(|| reference_98a41acab77b2658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17F56203ED0733D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17f56203ed0733d2(regime);
                    bencher.iter(|| native_17f56203ed0733d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17F56203ED0733D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17f56203ed0733d2(regime);
                    bencher.iter(|| rust_17f56203ed0733d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17F56203ED0733D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17f56203ed0733d2(regime);
                    bencher.iter(|| reference_17f56203ed0733d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5B0E1A0875A2229.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5b0e1a0875a2229(regime);
                    bencher.iter(|| native_b5b0e1a0875a2229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5B0E1A0875A2229.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5b0e1a0875a2229(regime);
                    bencher.iter(|| rust_b5b0e1a0875a2229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5B0E1A0875A2229.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5b0e1a0875a2229(regime);
                    bencher.iter(|| reference_b5b0e1a0875a2229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77EF74013082BA72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77ef74013082ba72(regime);
                    bencher.iter(|| native_77ef74013082ba72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77EF74013082BA72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77ef74013082ba72(regime);
                    bencher.iter(|| rust_77ef74013082ba72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77EF74013082BA72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77ef74013082ba72(regime);
                    bencher.iter(|| reference_77ef74013082ba72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_890DC2681066C42E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_890dc2681066c42e(regime);
                    bencher.iter(|| native_890dc2681066c42e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_890DC2681066C42E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_890dc2681066c42e(regime);
                    bencher.iter(|| rust_890dc2681066c42e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_890DC2681066C42E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_890dc2681066c42e(regime);
                    bencher.iter(|| reference_890dc2681066c42e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82BD800E0A2894AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82bd800e0a2894ae(regime);
                    bencher.iter(|| native_82bd800e0a2894ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82BD800E0A2894AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82bd800e0a2894ae(regime);
                    bencher.iter(|| rust_82bd800e0a2894ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82BD800E0A2894AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82bd800e0a2894ae(regime);
                    bencher.iter(|| reference_82bd800e0a2894ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA27CE0C80486A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa27ce0c80486a1b(regime);
                    bencher.iter(|| native_aa27ce0c80486a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA27CE0C80486A1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa27ce0c80486a1b(regime);
                    bencher.iter(|| rust_aa27ce0c80486a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA27CE0C80486A1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa27ce0c80486a1b(regime);
                    bencher.iter(|| reference_aa27ce0c80486a1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A34E595BB7AF58B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a34e595bb7af58b9(regime);
                    bencher.iter(|| native_a34e595bb7af58b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A34E595BB7AF58B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a34e595bb7af58b9(regime);
                    bencher.iter(|| rust_a34e595bb7af58b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A34E595BB7AF58B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a34e595bb7af58b9(regime);
                    bencher.iter(|| reference_a34e595bb7af58b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C858DD91E23537D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c858dd91e23537d(regime);
                    bencher.iter(|| native_2c858dd91e23537d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C858DD91E23537D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c858dd91e23537d(regime);
                    bencher.iter(|| rust_2c858dd91e23537d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C858DD91E23537D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c858dd91e23537d(regime);
                    bencher.iter(|| reference_2c858dd91e23537d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE447B52AE87584E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce447b52ae87584e(regime);
                    bencher.iter(|| rust_ce447b52ae87584e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE447B52AE87584E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce447b52ae87584e(regime);
                    bencher.iter(|| reference_ce447b52ae87584e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D8EAA95EF0A4F37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d8eaa95ef0a4f37(regime);
                    bencher.iter(|| native_3d8eaa95ef0a4f37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D8EAA95EF0A4F37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d8eaa95ef0a4f37(regime);
                    bencher.iter(|| rust_3d8eaa95ef0a4f37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D8EAA95EF0A4F37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d8eaa95ef0a4f37(regime);
                    bencher.iter(|| reference_3d8eaa95ef0a4f37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C909E2B7E2223E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c909e2b7e2223e0(regime);
                    bencher.iter(|| native_1c909e2b7e2223e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C909E2B7E2223E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c909e2b7e2223e0(regime);
                    bencher.iter(|| rust_1c909e2b7e2223e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C909E2B7E2223E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c909e2b7e2223e0(regime);
                    bencher.iter(|| reference_1c909e2b7e2223e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA57FCCCC02073AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca57fcccc02073af(regime);
                    bencher.iter(|| rust_ca57fcccc02073af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA57FCCCC02073AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca57fcccc02073af(regime);
                    bencher.iter(|| reference_ca57fcccc02073af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA423D53825B98FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea423d53825b98ff(regime);
                    bencher.iter(|| native_ea423d53825b98ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA423D53825B98FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea423d53825b98ff(regime);
                    bencher.iter(|| rust_ea423d53825b98ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA423D53825B98FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea423d53825b98ff(regime);
                    bencher.iter(|| reference_ea423d53825b98ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_601CD61C09B30BA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_601cd61c09b30ba2(regime);
                    bencher.iter(|| native_601cd61c09b30ba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_601CD61C09B30BA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_601cd61c09b30ba2(regime);
                    bencher.iter(|| rust_601cd61c09b30ba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_601CD61C09B30BA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_601cd61c09b30ba2(regime);
                    bencher.iter(|| reference_601cd61c09b30ba2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F32D22A605E16BE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f32d22a605e16be3(regime);
                    bencher.iter(|| native_f32d22a605e16be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F32D22A605E16BE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f32d22a605e16be3(regime);
                    bencher.iter(|| rust_f32d22a605e16be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F32D22A605E16BE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f32d22a605e16be3(regime);
                    bencher.iter(|| reference_f32d22a605e16be3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACDB5A88F267C540.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acdb5a88f267c540(regime);
                    bencher.iter(|| native_acdb5a88f267c540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACDB5A88F267C540.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acdb5a88f267c540(regime);
                    bencher.iter(|| rust_acdb5a88f267c540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACDB5A88F267C540.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acdb5a88f267c540(regime);
                    bencher.iter(|| reference_acdb5a88f267c540(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8993DCB39390969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8993dcb39390969(regime);
                    bencher.iter(|| native_d8993dcb39390969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8993DCB39390969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8993dcb39390969(regime);
                    bencher.iter(|| rust_d8993dcb39390969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8993DCB39390969.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8993dcb39390969(regime);
                    bencher.iter(|| reference_d8993dcb39390969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58474EF6A61890DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58474ef6a61890df(regime);
                    bencher.iter(|| native_58474ef6a61890df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58474EF6A61890DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58474ef6a61890df(regime);
                    bencher.iter(|| rust_58474ef6a61890df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58474EF6A61890DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58474ef6a61890df(regime);
                    bencher.iter(|| reference_58474ef6a61890df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDA494C4F9415826.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cda494c4f9415826(regime);
                    bencher.iter(|| native_cda494c4f9415826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDA494C4F9415826.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cda494c4f9415826(regime);
                    bencher.iter(|| rust_cda494c4f9415826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDA494C4F9415826.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cda494c4f9415826(regime);
                    bencher.iter(|| reference_cda494c4f9415826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F3213591A719B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f3213591a719b2f(regime);
                    bencher.iter(|| native_6f3213591a719b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F3213591A719B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f3213591a719b2f(regime);
                    bencher.iter(|| rust_6f3213591a719b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F3213591A719B2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f3213591a719b2f(regime);
                    bencher.iter(|| reference_6f3213591a719b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59E284A61C3DABE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59e284a61c3dabe9(regime);
                    bencher.iter(|| native_59e284a61c3dabe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59E284A61C3DABE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59e284a61c3dabe9(regime);
                    bencher.iter(|| rust_59e284a61c3dabe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59E284A61C3DABE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59e284a61c3dabe9(regime);
                    bencher.iter(|| reference_59e284a61c3dabe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9C5121E72BE4E55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9c5121e72be4e55(regime);
                    bencher.iter(|| native_a9c5121e72be4e55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9C5121E72BE4E55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9c5121e72be4e55(regime);
                    bencher.iter(|| rust_a9c5121e72be4e55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9C5121E72BE4E55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9c5121e72be4e55(regime);
                    bencher.iter(|| reference_a9c5121e72be4e55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBFBE6A04C788053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbfbe6a04c788053(regime);
                    bencher.iter(|| native_bbfbe6a04c788053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBFBE6A04C788053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbfbe6a04c788053(regime);
                    bencher.iter(|| rust_bbfbe6a04c788053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBFBE6A04C788053.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbfbe6a04c788053(regime);
                    bencher.iter(|| reference_bbfbe6a04c788053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BDE91C788D1A4DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bde91c788d1a4da(regime);
                    bencher.iter(|| native_7bde91c788d1a4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BDE91C788D1A4DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bde91c788d1a4da(regime);
                    bencher.iter(|| rust_7bde91c788d1a4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BDE91C788D1A4DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bde91c788d1a4da(regime);
                    bencher.iter(|| reference_7bde91c788d1a4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A60A45FF9F11234B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a60a45ff9f11234b(regime);
                    bencher.iter(|| native_a60a45ff9f11234b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A60A45FF9F11234B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a60a45ff9f11234b(regime);
                    bencher.iter(|| rust_a60a45ff9f11234b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A60A45FF9F11234B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a60a45ff9f11234b(regime);
                    bencher.iter(|| reference_a60a45ff9f11234b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_24A4800C7DE48F5D , RUST_24A4800C7DE48F5D , REFERENCE_24A4800C7DE48F5D , NATIVE_CF7EC1D642DB1D60 , RUST_CF7EC1D642DB1D60 , REFERENCE_CF7EC1D642DB1D60 , NATIVE_81B16FD70D2D1FB2 , RUST_81B16FD70D2D1FB2 , REFERENCE_81B16FD70D2D1FB2 , NATIVE_5F5B3DFA66AFD80C , RUST_5F5B3DFA66AFD80C , REFERENCE_5F5B3DFA66AFD80C , NATIVE_BBA805E822C5EA83 , RUST_BBA805E822C5EA83 , REFERENCE_BBA805E822C5EA83 , NATIVE_558481059178209A , RUST_558481059178209A , REFERENCE_558481059178209A , NATIVE_98A41ACAB77B2658 , RUST_98A41ACAB77B2658 , REFERENCE_98A41ACAB77B2658 , NATIVE_17F56203ED0733D2 , RUST_17F56203ED0733D2 , REFERENCE_17F56203ED0733D2 , NATIVE_B5B0E1A0875A2229 , RUST_B5B0E1A0875A2229 , REFERENCE_B5B0E1A0875A2229 , NATIVE_77EF74013082BA72 , RUST_77EF74013082BA72 , REFERENCE_77EF74013082BA72 , NATIVE_890DC2681066C42E , RUST_890DC2681066C42E , REFERENCE_890DC2681066C42E , NATIVE_82BD800E0A2894AE , RUST_82BD800E0A2894AE , REFERENCE_82BD800E0A2894AE , NATIVE_AA27CE0C80486A1B , RUST_AA27CE0C80486A1B , REFERENCE_AA27CE0C80486A1B , NATIVE_A34E595BB7AF58B9 , RUST_A34E595BB7AF58B9 , REFERENCE_A34E595BB7AF58B9 , NATIVE_2C858DD91E23537D , RUST_2C858DD91E23537D , REFERENCE_2C858DD91E23537D , RUST_CE447B52AE87584E , REFERENCE_CE447B52AE87584E , NATIVE_3D8EAA95EF0A4F37 , RUST_3D8EAA95EF0A4F37 , REFERENCE_3D8EAA95EF0A4F37 , NATIVE_1C909E2B7E2223E0 , RUST_1C909E2B7E2223E0 , REFERENCE_1C909E2B7E2223E0 , RUST_CA57FCCCC02073AF , REFERENCE_CA57FCCCC02073AF , NATIVE_EA423D53825B98FF , RUST_EA423D53825B98FF , REFERENCE_EA423D53825B98FF , NATIVE_601CD61C09B30BA2 , RUST_601CD61C09B30BA2 , REFERENCE_601CD61C09B30BA2 , NATIVE_F32D22A605E16BE3 , RUST_F32D22A605E16BE3 , REFERENCE_F32D22A605E16BE3 , NATIVE_ACDB5A88F267C540 , RUST_ACDB5A88F267C540 , REFERENCE_ACDB5A88F267C540 , NATIVE_D8993DCB39390969 , RUST_D8993DCB39390969 , REFERENCE_D8993DCB39390969 , NATIVE_58474EF6A61890DF , RUST_58474EF6A61890DF , REFERENCE_58474EF6A61890DF , NATIVE_CDA494C4F9415826 , RUST_CDA494C4F9415826 , REFERENCE_CDA494C4F9415826 , NATIVE_6F3213591A719B2F , RUST_6F3213591A719B2F , REFERENCE_6F3213591A719B2F , NATIVE_59E284A61C3DABE9 , RUST_59E284A61C3DABE9 , REFERENCE_59E284A61C3DABE9 , NATIVE_A9C5121E72BE4E55 , RUST_A9C5121E72BE4E55 , REFERENCE_A9C5121E72BE4E55 , NATIVE_BBFBE6A04C788053 , RUST_BBFBE6A04C788053 , REFERENCE_BBFBE6A04C788053 , NATIVE_7BDE91C788D1A4DA , RUST_7BDE91C788D1A4DA , REFERENCE_7BDE91C788D1A4DA , NATIVE_A60A45FF9F11234B , RUST_A60A45FF9F11234B , REFERENCE_A60A45FF9F11234B] , } , } ,);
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
