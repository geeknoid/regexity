//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_004";
regexity::regex!(Native0, "\\bprettyprinted\\b", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\bprettyprinted\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\bxml\\b", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\bxml\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\bno-warning-comments\\b", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\bno-warning-comments\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\bprettyprint\\b", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\bprettyprint\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\barborist\\b", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\barborist\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\bCURRENT_MODULE\\b", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\bCURRENT_MODULE\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\bawait\\b", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\bawait\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\bfill\\b", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\bfill\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\bnpm\\b", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\bnpm\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\biota\\b", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\biota\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bof\\b", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bof\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\bnpm run\\b", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\bnpm run\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\btoo much recursion\\b", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\btoo much recursion\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "Texture$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Texture$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "%$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "%$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "'$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "'$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, " $", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, " $", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\"$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\"$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "=$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "=$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, ";$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, ";$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ":$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ":$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.mts$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.mts$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "@$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "@$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, " TARGET_DIR$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, " TARGET_DIR$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, ":exit$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, ":exit$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ";base64$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ";base64$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\.html$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\.html$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\.webmanifest$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\.webmanifest$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\*\\*\\/\\*$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\*\\*\\/\\*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Loader$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Loader$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "PassNode$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "PassNode$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "queueHooks$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "queueHooks$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7959usize,
        id: "4f4c2df6eb608419",
        pattern: "\\bprettyprinted\\b",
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
        index: 8006usize,
        id: "52cadcffa62b8e12",
        pattern: "\\bxml\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 7940usize,
        id: "5a76b61a37b36154",
        pattern: "\\bno-warning-comments\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-warning-comments.js",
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
        index: 7958usize,
        id: "5cf0bb6d90d8dda4",
        pattern: "\\bprettyprint\\b",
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
        index: 7863usize,
        id: "666464a2df8da2cb",
        pattern: "\\barborist\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/debug.js",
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
        index: 7764usize,
        id: "695917803f8b9ae7",
        pattern: "\\bCURRENT_MODULE\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-internal-serializables.js",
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
        index: 7882usize,
        id: "6a95eed5a866677d",
        pattern: "\\bawait\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/topLevelAwait.ts",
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
        index: 7911usize,
        id: "78f4de8343272eb0",
        pattern: "\\bfill\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 7943usize,
        id: "7bd1359731a06f22",
        pattern: "\\bnpm\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/template.ts",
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
        index: 7923usize,
        id: "85792fb91cdbaa4e",
        pattern: "\\biota\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 7945usize,
        id: "ad0ab632054cff9c",
        pattern: "\\bof\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 7942usize,
        id: "baba90b8fc4aa90b",
        pattern: "\\bnpm run\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/create-astro/src/actions/template.ts",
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
        index: 7996usize,
        id: "d4d6aa34efdd327a",
        pattern: "\\btoo much recursion\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
        index: 5193usize,
        id: "06eb3720d0267150",
        pattern: "Texture$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 343usize,
        id: "07b4ee07b480d82c",
        pattern: "%$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/config/migrate-js-config.ts",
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
        index: 462usize,
        id: "07bb7207b4862426",
        pattern: "'$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/scripts/cmd/build.js",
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
        index: 89usize,
        id: "07c5a407b48ecda1",
        pattern: " $",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 260usize,
        id: "07cc7007b49493f3",
        pattern: "\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/workspace/projects-filter/src/getChangedProjects.ts",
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
        index: 4487usize,
        id: "08067e07b4c62404",
        pattern: "=$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 4187usize,
        id: "081aa207b4d70a3a",
        pattern: ";$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/massage-ast/index.js",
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
        index: 3709usize,
        id: "081e0007b4d9dfcb",
        pattern: ":$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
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
        index: 6755usize,
        id: "08f970b6fc79ef61",
        pattern: "\\.mts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 4520usize,
        id: "090c2407b5a469c1",
        pattern: "@$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmexec/lib/index.js",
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
        index: 150usize,
        id: "0da28819b59094e6",
        pattern: " TARGET_DIR$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 3737usize,
        id: "12397e6f4697c22b",
        pattern: ":exit$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/linter/esquery.js",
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
        index: 4196usize,
        id: "14714995b8eb9273",
        pattern: ";base64$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/webkit/webview/wvPage.ts",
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
        index: 6729usize,
        id: "1542efc538656162",
        pattern: "\\.html$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/create-parcel/templates/react-static/src/client.tsx",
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
        index: 6784usize,
        id: "19dbbe6370d1a1fa",
        pattern: "\\.webmanifest$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 6565usize,
        id: "1a59463696fe990e",
        pattern: "\\*\\*\\/\\*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/eslint.config.js",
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
        index: 4943usize,
        id: "1e7685ed4e7918d2",
        pattern: "Loader$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 5073usize,
        id: "1f0d9e921b510140",
        pattern: "PassNode$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 13680usize,
        id: "236e97b503ec1d58",
        pattern: "queueHooks$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/effects.js",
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
    fn setup_native_4f4c2df6eb608419(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F4C2DF6EB608419,
        GROUP_NAME,
        "count_javascript_bprettyprinted_b_4f4c2df6eb608419"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f4c2df6eb608419)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f4c2df6eb608419)]
    fn native_4f4c2df6eb608419(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f4c2df6eb608419"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f4c2df6eb608419(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F4C2DF6EB608419,
        GROUP_NAME,
        "count_rust_bprettyprinted_b_4f4c2df6eb608419"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f4c2df6eb608419)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f4c2df6eb608419)]
    fn rust_4f4c2df6eb608419(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f4c2df6eb608419"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f4c2df6eb608419(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F4C2DF6EB608419,
        GROUP_NAME,
        "count_rust_bprettyprinted_b_4f4c2df6eb608419"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f4c2df6eb608419)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f4c2df6eb608419)]
    fn reference_4f4c2df6eb608419(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f4c2df6eb608419"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52cadcffa62b8e12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52CADCFFA62B8E12,
        GROUP_NAME,
        "count_javascript_bxml_b_52cadcffa62b8e12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::space_run(args = (8usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::alternating(args = (10usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52cadcffa62b8e12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52cadcffa62b8e12)]
    fn native_52cadcffa62b8e12(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52cadcffa62b8e12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52cadcffa62b8e12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52CADCFFA62B8E12,
        GROUP_NAME,
        "count_rust_bxml_b_52cadcffa62b8e12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52cadcffa62b8e12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52cadcffa62b8e12)]
    fn rust_52cadcffa62b8e12(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52cadcffa62b8e12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52cadcffa62b8e12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CADCFFA62B8E12,
        GROUP_NAME,
        "count_rust_bxml_b_52cadcffa62b8e12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52cadcffa62b8e12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52cadcffa62b8e12)]
    fn reference_52cadcffa62b8e12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52cadcffa62b8e12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a76b61a37b36154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A76B61A37B36154,
        GROUP_NAME,
        "count_javascript_bno_warning_comments_b_5a76b61a37b36154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a76b61a37b36154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a76b61a37b36154)]
    fn native_5a76b61a37b36154(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a76b61a37b36154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a76b61a37b36154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A76B61A37B36154,
        GROUP_NAME,
        "count_rust_bno_warning_comments_b_5a76b61a37b36154"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a76b61a37b36154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a76b61a37b36154)]
    fn rust_5a76b61a37b36154(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a76b61a37b36154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a76b61a37b36154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A76B61A37B36154,
        GROUP_NAME,
        "count_rust_bno_warning_comments_b_5a76b61a37b36154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a76b61a37b36154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a76b61a37b36154)]
    fn reference_5a76b61a37b36154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a76b61a37b36154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5cf0bb6d90d8dda4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CF0BB6D90D8DDA4,
        GROUP_NAME,
        "count_javascript_bprettyprint_b_5cf0bb6d90d8dda4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::space_run(args = (8usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::alternating(args = (10usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5cf0bb6d90d8dda4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5cf0bb6d90d8dda4)]
    fn native_5cf0bb6d90d8dda4(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5cf0bb6d90d8dda4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cf0bb6d90d8dda4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CF0BB6D90D8DDA4,
        GROUP_NAME,
        "count_rust_bprettyprint_b_5cf0bb6d90d8dda4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cf0bb6d90d8dda4)]
    fn rust_5cf0bb6d90d8dda4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cf0bb6d90d8dda4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cf0bb6d90d8dda4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CF0BB6D90D8DDA4,
        GROUP_NAME,
        "count_rust_bprettyprint_b_5cf0bb6d90d8dda4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cf0bb6d90d8dda4)]
    fn reference_5cf0bb6d90d8dda4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cf0bb6d90d8dda4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_666464a2df8da2cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_666464A2DF8DA2CB,
        GROUP_NAME,
        "count_javascript_barborist_b_666464a2df8da2cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_666464a2df8da2cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_666464a2df8da2cb)]
    fn native_666464a2df8da2cb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_666464a2df8da2cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_666464a2df8da2cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_666464A2DF8DA2CB,
        GROUP_NAME,
        "count_rust_barborist_b_666464a2df8da2cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_666464a2df8da2cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_666464a2df8da2cb)]
    fn rust_666464a2df8da2cb(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_666464a2df8da2cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_666464a2df8da2cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_666464A2DF8DA2CB,
        GROUP_NAME,
        "count_rust_barborist_b_666464a2df8da2cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_666464a2df8da2cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_666464a2df8da2cb)]
    fn reference_666464a2df8da2cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_666464a2df8da2cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_695917803f8b9ae7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_695917803F8B9AE7,
        GROUP_NAME,
        "count_javascript_bcurrent_module_b_695917803f8b9ae7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::space_run(args = (8usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::alternating(args = (10usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_695917803f8b9ae7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_695917803f8b9ae7)]
    fn native_695917803f8b9ae7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_695917803f8b9ae7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_695917803f8b9ae7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_695917803F8B9AE7,
        GROUP_NAME,
        "count_rust_bcurrent_module_b_695917803f8b9ae7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_695917803f8b9ae7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_695917803f8b9ae7)]
    fn rust_695917803f8b9ae7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_695917803f8b9ae7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_695917803f8b9ae7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_695917803F8B9AE7,
        GROUP_NAME,
        "count_rust_bcurrent_module_b_695917803f8b9ae7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_695917803f8b9ae7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_695917803f8b9ae7)]
    fn reference_695917803f8b9ae7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_695917803f8b9ae7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a95eed5a866677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A95EED5A866677D,
        GROUP_NAME,
        "count_javascript_bawait_b_6a95eed5a866677d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a95eed5a866677d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a95eed5a866677d)]
    fn native_6a95eed5a866677d(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a95eed5a866677d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a95eed5a866677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A95EED5A866677D,
        GROUP_NAME,
        "count_rust_bawait_b_6a95eed5a866677d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a95eed5a866677d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a95eed5a866677d)]
    fn rust_6a95eed5a866677d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a95eed5a866677d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a95eed5a866677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A95EED5A866677D,
        GROUP_NAME,
        "count_rust_bawait_b_6a95eed5a866677d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a95eed5a866677d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a95eed5a866677d)]
    fn reference_6a95eed5a866677d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a95eed5a866677d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78f4de8343272eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78F4DE8343272EB0,
        GROUP_NAME,
        "count_javascript_bfill_b_78f4de8343272eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78f4de8343272eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78f4de8343272eb0)]
    fn native_78f4de8343272eb0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78f4de8343272eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78f4de8343272eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78F4DE8343272EB0,
        GROUP_NAME,
        "count_rust_bfill_b_78f4de8343272eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78f4de8343272eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78f4de8343272eb0)]
    fn rust_78f4de8343272eb0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78f4de8343272eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78f4de8343272eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78F4DE8343272EB0,
        GROUP_NAME,
        "count_rust_bfill_b_78f4de8343272eb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78f4de8343272eb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78f4de8343272eb0)]
    fn reference_78f4de8343272eb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78f4de8343272eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bd1359731a06f22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BD1359731A06F22,
        GROUP_NAME,
        "count_javascript_bnpm_b_7bd1359731a06f22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bd1359731a06f22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bd1359731a06f22)]
    fn native_7bd1359731a06f22(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bd1359731a06f22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bd1359731a06f22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BD1359731A06F22,
        GROUP_NAME,
        "count_rust_bnpm_b_7bd1359731a06f22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bd1359731a06f22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bd1359731a06f22)]
    fn rust_7bd1359731a06f22(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bd1359731a06f22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bd1359731a06f22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BD1359731A06F22,
        GROUP_NAME,
        "count_rust_bnpm_b_7bd1359731a06f22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bd1359731a06f22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bd1359731a06f22)]
    fn reference_7bd1359731a06f22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bd1359731a06f22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85792fb91cdbaa4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85792FB91CDBAA4E,
        GROUP_NAME,
        "count_javascript_biota_b_85792fb91cdbaa4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85792fb91cdbaa4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85792fb91cdbaa4e)]
    fn native_85792fb91cdbaa4e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85792fb91cdbaa4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85792fb91cdbaa4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85792FB91CDBAA4E,
        GROUP_NAME,
        "count_rust_biota_b_85792fb91cdbaa4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85792fb91cdbaa4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85792fb91cdbaa4e)]
    fn rust_85792fb91cdbaa4e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85792fb91cdbaa4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85792fb91cdbaa4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85792FB91CDBAA4E,
        GROUP_NAME,
        "count_rust_biota_b_85792fb91cdbaa4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85792fb91cdbaa4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85792fb91cdbaa4e)]
    fn reference_85792fb91cdbaa4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85792fb91cdbaa4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad0ab632054cff9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD0AB632054CFF9C,
        GROUP_NAME,
        "count_javascript_bof_b_ad0ab632054cff9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad0ab632054cff9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad0ab632054cff9c)]
    fn native_ad0ab632054cff9c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad0ab632054cff9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad0ab632054cff9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD0AB632054CFF9C, GROUP_NAME, "count_rust_bof_b_ad0ab632054cff9c")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad0ab632054cff9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad0ab632054cff9c)]
    fn rust_ad0ab632054cff9c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad0ab632054cff9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad0ab632054cff9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD0AB632054CFF9C,
        GROUP_NAME,
        "count_rust_bof_b_ad0ab632054cff9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad0ab632054cff9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad0ab632054cff9c)]
    fn reference_ad0ab632054cff9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad0ab632054cff9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baba90b8fc4aa90b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BABA90B8FC4AA90B,
        GROUP_NAME,
        "count_javascript_bnpm_run_b_baba90b8fc4aa90b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::space_run(args = (8usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::alternating(args = (10usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baba90b8fc4aa90b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baba90b8fc4aa90b)]
    fn native_baba90b8fc4aa90b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baba90b8fc4aa90b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baba90b8fc4aa90b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BABA90B8FC4AA90B,
        GROUP_NAME,
        "count_rust_bnpm_run_b_baba90b8fc4aa90b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baba90b8fc4aa90b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baba90b8fc4aa90b)]
    fn rust_baba90b8fc4aa90b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baba90b8fc4aa90b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baba90b8fc4aa90b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BABA90B8FC4AA90B,
        GROUP_NAME,
        "count_rust_bnpm_run_b_baba90b8fc4aa90b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baba90b8fc4aa90b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baba90b8fc4aa90b)]
    fn reference_baba90b8fc4aa90b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baba90b8fc4aa90b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4d6aa34efdd327a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4D6AA34EFDD327A,
        GROUP_NAME,
        "count_javascript_btoo_much_recursion_b_d4d6aa34efdd327a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4d6aa34efdd327a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4d6aa34efdd327a)]
    fn native_d4d6aa34efdd327a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4d6aa34efdd327a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4d6aa34efdd327a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4D6AA34EFDD327A,
        GROUP_NAME,
        "count_rust_btoo_much_recursion_b_d4d6aa34efdd327a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4d6aa34efdd327a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4d6aa34efdd327a)]
    fn rust_d4d6aa34efdd327a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4d6aa34efdd327a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4d6aa34efdd327a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4D6AA34EFDD327A,
        GROUP_NAME,
        "count_rust_btoo_much_recursion_b_d4d6aa34efdd327a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4d6aa34efdd327a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4d6aa34efdd327a)]
    fn reference_d4d6aa34efdd327a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4d6aa34efdd327a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06eb3720d0267150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06EB3720D0267150,
        GROUP_NAME,
        "count_rust_texture_06eb3720d0267150"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06eb3720d0267150)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06eb3720d0267150)]
    fn rust_06eb3720d0267150(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06eb3720d0267150"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06eb3720d0267150(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06EB3720D0267150,
        GROUP_NAME,
        "count_rust_texture_06eb3720d0267150"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06eb3720d0267150)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06eb3720d0267150)]
    fn reference_06eb3720d0267150(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06eb3720d0267150"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07b4ee07b480d82c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07B4EE07B480D82C,
        GROUP_NAME,
        "count_rust_pattern_07b4ee07b480d82c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07b4ee07b480d82c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07b4ee07b480d82c)]
    fn rust_07b4ee07b480d82c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07b4ee07b480d82c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07b4ee07b480d82c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07B4EE07B480D82C,
        GROUP_NAME,
        "count_rust_pattern_07b4ee07b480d82c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07b4ee07b480d82c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07b4ee07b480d82c)]
    fn reference_07b4ee07b480d82c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07b4ee07b480d82c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07bb7207b4862426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07BB7207B4862426,
        GROUP_NAME,
        "count_rust_pattern_07bb7207b4862426"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07bb7207b4862426)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07bb7207b4862426)]
    fn rust_07bb7207b4862426(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07bb7207b4862426"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07bb7207b4862426(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07BB7207B4862426,
        GROUP_NAME,
        "count_rust_pattern_07bb7207b4862426"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07bb7207b4862426)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07bb7207b4862426)]
    fn reference_07bb7207b4862426(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07bb7207b4862426"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07c5a407b48ecda1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07C5A407B48ECDA1,
        GROUP_NAME,
        "count_rust_pattern_07c5a407b48ecda1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07c5a407b48ecda1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07c5a407b48ecda1)]
    fn rust_07c5a407b48ecda1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07c5a407b48ecda1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07c5a407b48ecda1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07C5A407B48ECDA1,
        GROUP_NAME,
        "count_rust_pattern_07c5a407b48ecda1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07c5a407b48ecda1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07c5a407b48ecda1)]
    fn reference_07c5a407b48ecda1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07c5a407b48ecda1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07cc7007b49493f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07CC7007B49493F3,
        GROUP_NAME,
        "count_rust_pattern_07cc7007b49493f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07cc7007b49493f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07cc7007b49493f3)]
    fn rust_07cc7007b49493f3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07cc7007b49493f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07cc7007b49493f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07CC7007B49493F3,
        GROUP_NAME,
        "count_rust_pattern_07cc7007b49493f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07cc7007b49493f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07cc7007b49493f3)]
    fn reference_07cc7007b49493f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07cc7007b49493f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08067e07b4c62404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08067E07B4C62404,
        GROUP_NAME,
        "count_rust_pattern_08067e07b4c62404"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08067e07b4c62404)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08067e07b4c62404)]
    fn rust_08067e07b4c62404(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08067e07b4c62404"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08067e07b4c62404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08067E07B4C62404,
        GROUP_NAME,
        "count_rust_pattern_08067e07b4c62404"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08067e07b4c62404)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08067e07b4c62404)]
    fn reference_08067e07b4c62404(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08067e07b4c62404"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_081aa207b4d70a3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_081AA207B4D70A3A,
        GROUP_NAME,
        "count_rust_pattern_081aa207b4d70a3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_081aa207b4d70a3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_081aa207b4d70a3a)]
    fn rust_081aa207b4d70a3a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_081aa207b4d70a3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_081aa207b4d70a3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_081AA207B4D70A3A,
        GROUP_NAME,
        "count_rust_pattern_081aa207b4d70a3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_081aa207b4d70a3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_081aa207b4d70a3a)]
    fn reference_081aa207b4d70a3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_081aa207b4d70a3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_081e0007b4d9dfcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_081E0007B4D9DFCB,
        GROUP_NAME,
        "count_rust_pattern_081e0007b4d9dfcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_081e0007b4d9dfcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_081e0007b4d9dfcb)]
    fn rust_081e0007b4d9dfcb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_081e0007b4d9dfcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_081e0007b4d9dfcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_081E0007B4D9DFCB,
        GROUP_NAME,
        "count_rust_pattern_081e0007b4d9dfcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_081e0007b4d9dfcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_081e0007b4d9dfcb)]
    fn reference_081e0007b4d9dfcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_081e0007b4d9dfcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08f970b6fc79ef61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08F970B6FC79EF61, GROUP_NAME, "count_rust_mts_08f970b6fc79ef61")]
    #[bench::empty(args = (0usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08f970b6fc79ef61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08f970b6fc79ef61)]
    fn rust_08f970b6fc79ef61(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08f970b6fc79ef61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08f970b6fc79ef61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08F970B6FC79EF61,
        GROUP_NAME,
        "count_rust_mts_08f970b6fc79ef61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08f970b6fc79ef61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08f970b6fc79ef61)]
    fn reference_08f970b6fc79ef61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08f970b6fc79ef61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_090c2407b5a469c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_090C2407B5A469C1,
        GROUP_NAME,
        "count_rust_pattern_090c2407b5a469c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_090c2407b5a469c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_090c2407b5a469c1)]
    fn rust_090c2407b5a469c1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_090c2407b5a469c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_090c2407b5a469c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_090C2407B5A469C1,
        GROUP_NAME,
        "count_rust_pattern_090c2407b5a469c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_090c2407b5a469c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_090c2407b5a469c1)]
    fn reference_090c2407b5a469c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_090c2407b5a469c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0da28819b59094e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DA28819B59094E6,
        GROUP_NAME,
        "count_rust_target_dir_0da28819b59094e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0da28819b59094e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0da28819b59094e6)]
    fn rust_0da28819b59094e6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0da28819b59094e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0da28819b59094e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DA28819B59094E6,
        GROUP_NAME,
        "count_rust_target_dir_0da28819b59094e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0da28819b59094e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0da28819b59094e6)]
    fn reference_0da28819b59094e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0da28819b59094e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12397e6f4697c22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_12397E6F4697C22B, GROUP_NAME, "count_rust_exit_12397e6f4697c22b")]
    #[bench::empty(args = (0usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12397e6f4697c22b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12397e6f4697c22b)]
    fn rust_12397e6f4697c22b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12397e6f4697c22b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12397e6f4697c22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12397E6F4697C22B,
        GROUP_NAME,
        "count_rust_exit_12397e6f4697c22b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12397e6f4697c22b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12397e6f4697c22b)]
    fn reference_12397e6f4697c22b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12397e6f4697c22b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14714995b8eb9273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14714995B8EB9273,
        GROUP_NAME,
        "count_rust_base64_14714995b8eb9273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14714995b8eb9273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14714995b8eb9273)]
    fn rust_14714995b8eb9273(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14714995b8eb9273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14714995b8eb9273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14714995B8EB9273,
        GROUP_NAME,
        "count_rust_base64_14714995b8eb9273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14714995b8eb9273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14714995b8eb9273)]
    fn reference_14714995b8eb9273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14714995b8eb9273"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1542efc538656162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1542EFC538656162, GROUP_NAME, "count_rust_html_1542efc538656162")]
    #[bench::empty(args = (0usize), setup = setup_rust_1542efc538656162)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1542efc538656162)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1542efc538656162)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1542efc538656162)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1542efc538656162)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1542efc538656162)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1542efc538656162)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1542efc538656162)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1542efc538656162)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1542efc538656162)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1542efc538656162)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1542efc538656162)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1542efc538656162)]
    fn rust_1542efc538656162(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1542efc538656162"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1542efc538656162(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1542EFC538656162,
        GROUP_NAME,
        "count_rust_html_1542efc538656162"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1542efc538656162)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1542efc538656162)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1542efc538656162)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1542efc538656162)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1542efc538656162)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1542efc538656162)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1542efc538656162)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1542efc538656162)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1542efc538656162)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1542efc538656162)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1542efc538656162)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1542efc538656162)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1542efc538656162)]
    fn reference_1542efc538656162(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1542efc538656162"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19dbbe6370d1a1fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19DBBE6370D1A1FA,
        GROUP_NAME,
        "count_rust_webmanifest_19dbbe6370d1a1fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19dbbe6370d1a1fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19dbbe6370d1a1fa)]
    fn rust_19dbbe6370d1a1fa(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19dbbe6370d1a1fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19dbbe6370d1a1fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19DBBE6370D1A1FA,
        GROUP_NAME,
        "count_rust_webmanifest_19dbbe6370d1a1fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19dbbe6370d1a1fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19dbbe6370d1a1fa)]
    fn reference_19dbbe6370d1a1fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19dbbe6370d1a1fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a59463696fe990e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A59463696FE990E,
        GROUP_NAME,
        "count_rust_pattern_1a59463696fe990e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a59463696fe990e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a59463696fe990e)]
    fn rust_1a59463696fe990e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a59463696fe990e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a59463696fe990e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A59463696FE990E,
        GROUP_NAME,
        "count_rust_pattern_1a59463696fe990e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a59463696fe990e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a59463696fe990e)]
    fn reference_1a59463696fe990e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a59463696fe990e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e7685ed4e7918d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E7685ED4E7918D2,
        GROUP_NAME,
        "count_rust_loader_1e7685ed4e7918d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e7685ed4e7918d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e7685ed4e7918d2)]
    fn rust_1e7685ed4e7918d2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e7685ed4e7918d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e7685ed4e7918d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E7685ED4E7918D2,
        GROUP_NAME,
        "count_rust_loader_1e7685ed4e7918d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e7685ed4e7918d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e7685ed4e7918d2)]
    fn reference_1e7685ed4e7918d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e7685ed4e7918d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f0d9e921b510140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F0D9E921B510140,
        GROUP_NAME,
        "count_rust_passnode_1f0d9e921b510140"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f0d9e921b510140)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f0d9e921b510140)]
    fn rust_1f0d9e921b510140(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f0d9e921b510140"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f0d9e921b510140(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F0D9E921B510140,
        GROUP_NAME,
        "count_rust_passnode_1f0d9e921b510140"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f0d9e921b510140)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f0d9e921b510140)]
    fn reference_1f0d9e921b510140(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f0d9e921b510140"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_236e97b503ec1d58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_236E97B503EC1D58,
        GROUP_NAME,
        "count_rust_queuehooks_236e97b503ec1d58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_236e97b503ec1d58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_236e97b503ec1d58)]
    fn rust_236e97b503ec1d58(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_236e97b503ec1d58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_236e97b503ec1d58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_236E97B503EC1D58,
        GROUP_NAME,
        "count_rust_queuehooks_236e97b503ec1d58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_236e97b503ec1d58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_236e97b503ec1d58)]
    fn reference_236e97b503ec1d58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_236e97b503ec1d58"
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
                criterion::BenchmarkId::new(NATIVE_4F4C2DF6EB608419.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f4c2df6eb608419(regime);
                    bencher.iter(|| native_4f4c2df6eb608419(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F4C2DF6EB608419.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f4c2df6eb608419(regime);
                    bencher.iter(|| rust_4f4c2df6eb608419(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F4C2DF6EB608419.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f4c2df6eb608419(regime);
                    bencher.iter(|| reference_4f4c2df6eb608419(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52CADCFFA62B8E12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52cadcffa62b8e12(regime);
                    bencher.iter(|| native_52cadcffa62b8e12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52CADCFFA62B8E12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52cadcffa62b8e12(regime);
                    bencher.iter(|| rust_52cadcffa62b8e12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CADCFFA62B8E12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52cadcffa62b8e12(regime);
                    bencher.iter(|| reference_52cadcffa62b8e12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A76B61A37B36154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a76b61a37b36154(regime);
                    bencher.iter(|| native_5a76b61a37b36154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A76B61A37B36154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a76b61a37b36154(regime);
                    bencher.iter(|| rust_5a76b61a37b36154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A76B61A37B36154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a76b61a37b36154(regime);
                    bencher.iter(|| reference_5a76b61a37b36154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CF0BB6D90D8DDA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5cf0bb6d90d8dda4(regime);
                    bencher.iter(|| native_5cf0bb6d90d8dda4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CF0BB6D90D8DDA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cf0bb6d90d8dda4(regime);
                    bencher.iter(|| rust_5cf0bb6d90d8dda4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CF0BB6D90D8DDA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cf0bb6d90d8dda4(regime);
                    bencher.iter(|| reference_5cf0bb6d90d8dda4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_666464A2DF8DA2CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_666464a2df8da2cb(regime);
                    bencher.iter(|| native_666464a2df8da2cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_666464A2DF8DA2CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_666464a2df8da2cb(regime);
                    bencher.iter(|| rust_666464a2df8da2cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_666464A2DF8DA2CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_666464a2df8da2cb(regime);
                    bencher.iter(|| reference_666464a2df8da2cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_695917803F8B9AE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_695917803f8b9ae7(regime);
                    bencher.iter(|| native_695917803f8b9ae7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_695917803F8B9AE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_695917803f8b9ae7(regime);
                    bencher.iter(|| rust_695917803f8b9ae7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_695917803F8B9AE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_695917803f8b9ae7(regime);
                    bencher.iter(|| reference_695917803f8b9ae7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A95EED5A866677D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a95eed5a866677d(regime);
                    bencher.iter(|| native_6a95eed5a866677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A95EED5A866677D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a95eed5a866677d(regime);
                    bencher.iter(|| rust_6a95eed5a866677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A95EED5A866677D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a95eed5a866677d(regime);
                    bencher.iter(|| reference_6a95eed5a866677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78F4DE8343272EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78f4de8343272eb0(regime);
                    bencher.iter(|| native_78f4de8343272eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78F4DE8343272EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78f4de8343272eb0(regime);
                    bencher.iter(|| rust_78f4de8343272eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78F4DE8343272EB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78f4de8343272eb0(regime);
                    bencher.iter(|| reference_78f4de8343272eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BD1359731A06F22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bd1359731a06f22(regime);
                    bencher.iter(|| native_7bd1359731a06f22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BD1359731A06F22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bd1359731a06f22(regime);
                    bencher.iter(|| rust_7bd1359731a06f22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BD1359731A06F22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bd1359731a06f22(regime);
                    bencher.iter(|| reference_7bd1359731a06f22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85792FB91CDBAA4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85792fb91cdbaa4e(regime);
                    bencher.iter(|| native_85792fb91cdbaa4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85792FB91CDBAA4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85792fb91cdbaa4e(regime);
                    bencher.iter(|| rust_85792fb91cdbaa4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85792FB91CDBAA4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85792fb91cdbaa4e(regime);
                    bencher.iter(|| reference_85792fb91cdbaa4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD0AB632054CFF9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad0ab632054cff9c(regime);
                    bencher.iter(|| native_ad0ab632054cff9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD0AB632054CFF9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad0ab632054cff9c(regime);
                    bencher.iter(|| rust_ad0ab632054cff9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD0AB632054CFF9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad0ab632054cff9c(regime);
                    bencher.iter(|| reference_ad0ab632054cff9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BABA90B8FC4AA90B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baba90b8fc4aa90b(regime);
                    bencher.iter(|| native_baba90b8fc4aa90b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BABA90B8FC4AA90B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baba90b8fc4aa90b(regime);
                    bencher.iter(|| rust_baba90b8fc4aa90b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BABA90B8FC4AA90B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baba90b8fc4aa90b(regime);
                    bencher.iter(|| reference_baba90b8fc4aa90b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4D6AA34EFDD327A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4d6aa34efdd327a(regime);
                    bencher.iter(|| native_d4d6aa34efdd327a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4D6AA34EFDD327A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4d6aa34efdd327a(regime);
                    bencher.iter(|| rust_d4d6aa34efdd327a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4D6AA34EFDD327A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4d6aa34efdd327a(regime);
                    bencher.iter(|| reference_d4d6aa34efdd327a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06EB3720D0267150.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06eb3720d0267150(regime);
                    bencher.iter(|| rust_06eb3720d0267150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06EB3720D0267150.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06eb3720d0267150(regime);
                    bencher.iter(|| reference_06eb3720d0267150(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07B4EE07B480D82C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07b4ee07b480d82c(regime);
                    bencher.iter(|| rust_07b4ee07b480d82c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07B4EE07B480D82C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07b4ee07b480d82c(regime);
                    bencher.iter(|| reference_07b4ee07b480d82c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07BB7207B4862426.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07bb7207b4862426(regime);
                    bencher.iter(|| rust_07bb7207b4862426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07BB7207B4862426.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07bb7207b4862426(regime);
                    bencher.iter(|| reference_07bb7207b4862426(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07C5A407B48ECDA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07c5a407b48ecda1(regime);
                    bencher.iter(|| rust_07c5a407b48ecda1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07C5A407B48ECDA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07c5a407b48ecda1(regime);
                    bencher.iter(|| reference_07c5a407b48ecda1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07CC7007B49493F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07cc7007b49493f3(regime);
                    bencher.iter(|| rust_07cc7007b49493f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07CC7007B49493F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07cc7007b49493f3(regime);
                    bencher.iter(|| reference_07cc7007b49493f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08067E07B4C62404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08067e07b4c62404(regime);
                    bencher.iter(|| rust_08067e07b4c62404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08067E07B4C62404.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08067e07b4c62404(regime);
                    bencher.iter(|| reference_08067e07b4c62404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_081AA207B4D70A3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_081aa207b4d70a3a(regime);
                    bencher.iter(|| rust_081aa207b4d70a3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_081AA207B4D70A3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_081aa207b4d70a3a(regime);
                    bencher.iter(|| reference_081aa207b4d70a3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_081E0007B4D9DFCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_081e0007b4d9dfcb(regime);
                    bencher.iter(|| rust_081e0007b4d9dfcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_081E0007B4D9DFCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_081e0007b4d9dfcb(regime);
                    bencher.iter(|| reference_081e0007b4d9dfcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08F970B6FC79EF61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08f970b6fc79ef61(regime);
                    bencher.iter(|| rust_08f970b6fc79ef61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08F970B6FC79EF61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08f970b6fc79ef61(regime);
                    bencher.iter(|| reference_08f970b6fc79ef61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_090C2407B5A469C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_090c2407b5a469c1(regime);
                    bencher.iter(|| rust_090c2407b5a469c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_090C2407B5A469C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_090c2407b5a469c1(regime);
                    bencher.iter(|| reference_090c2407b5a469c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DA28819B59094E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0da28819b59094e6(regime);
                    bencher.iter(|| rust_0da28819b59094e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DA28819B59094E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0da28819b59094e6(regime);
                    bencher.iter(|| reference_0da28819b59094e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12397E6F4697C22B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12397e6f4697c22b(regime);
                    bencher.iter(|| rust_12397e6f4697c22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12397E6F4697C22B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12397e6f4697c22b(regime);
                    bencher.iter(|| reference_12397e6f4697c22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14714995B8EB9273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14714995b8eb9273(regime);
                    bencher.iter(|| rust_14714995b8eb9273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14714995B8EB9273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14714995b8eb9273(regime);
                    bencher.iter(|| reference_14714995b8eb9273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1542EFC538656162.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1542efc538656162(regime);
                    bencher.iter(|| rust_1542efc538656162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1542EFC538656162.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1542efc538656162(regime);
                    bencher.iter(|| reference_1542efc538656162(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19DBBE6370D1A1FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19dbbe6370d1a1fa(regime);
                    bencher.iter(|| rust_19dbbe6370d1a1fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19DBBE6370D1A1FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19dbbe6370d1a1fa(regime);
                    bencher.iter(|| reference_19dbbe6370d1a1fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A59463696FE990E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a59463696fe990e(regime);
                    bencher.iter(|| rust_1a59463696fe990e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A59463696FE990E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a59463696fe990e(regime);
                    bencher.iter(|| reference_1a59463696fe990e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E7685ED4E7918D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e7685ed4e7918d2(regime);
                    bencher.iter(|| rust_1e7685ed4e7918d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E7685ED4E7918D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e7685ed4e7918d2(regime);
                    bencher.iter(|| reference_1e7685ed4e7918d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F0D9E921B510140.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f0d9e921b510140(regime);
                    bencher.iter(|| rust_1f0d9e921b510140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F0D9E921B510140.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f0d9e921b510140(regime);
                    bencher.iter(|| reference_1f0d9e921b510140(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_236E97B503EC1D58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_236e97b503ec1d58(regime);
                    bencher.iter(|| rust_236e97b503ec1d58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_236E97B503EC1D58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_236e97b503ec1d58(regime);
                    bencher.iter(|| reference_236e97b503ec1d58(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4F4C2DF6EB608419 , RUST_4F4C2DF6EB608419 , REFERENCE_4F4C2DF6EB608419 , NATIVE_52CADCFFA62B8E12 , RUST_52CADCFFA62B8E12 , REFERENCE_52CADCFFA62B8E12 , NATIVE_5A76B61A37B36154 , RUST_5A76B61A37B36154 , REFERENCE_5A76B61A37B36154 , NATIVE_5CF0BB6D90D8DDA4 , RUST_5CF0BB6D90D8DDA4 , REFERENCE_5CF0BB6D90D8DDA4 , NATIVE_666464A2DF8DA2CB , RUST_666464A2DF8DA2CB , REFERENCE_666464A2DF8DA2CB , NATIVE_695917803F8B9AE7 , RUST_695917803F8B9AE7 , REFERENCE_695917803F8B9AE7 , NATIVE_6A95EED5A866677D , RUST_6A95EED5A866677D , REFERENCE_6A95EED5A866677D , NATIVE_78F4DE8343272EB0 , RUST_78F4DE8343272EB0 , REFERENCE_78F4DE8343272EB0 , NATIVE_7BD1359731A06F22 , RUST_7BD1359731A06F22 , REFERENCE_7BD1359731A06F22 , NATIVE_85792FB91CDBAA4E , RUST_85792FB91CDBAA4E , REFERENCE_85792FB91CDBAA4E , NATIVE_AD0AB632054CFF9C , RUST_AD0AB632054CFF9C , REFERENCE_AD0AB632054CFF9C , NATIVE_BABA90B8FC4AA90B , RUST_BABA90B8FC4AA90B , REFERENCE_BABA90B8FC4AA90B , NATIVE_D4D6AA34EFDD327A , RUST_D4D6AA34EFDD327A , REFERENCE_D4D6AA34EFDD327A , RUST_06EB3720D0267150 , REFERENCE_06EB3720D0267150 , RUST_07B4EE07B480D82C , REFERENCE_07B4EE07B480D82C , RUST_07BB7207B4862426 , REFERENCE_07BB7207B4862426 , RUST_07C5A407B48ECDA1 , REFERENCE_07C5A407B48ECDA1 , RUST_07CC7007B49493F3 , REFERENCE_07CC7007B49493F3 , RUST_08067E07B4C62404 , REFERENCE_08067E07B4C62404 , RUST_081AA207B4D70A3A , REFERENCE_081AA207B4D70A3A , RUST_081E0007B4D9DFCB , REFERENCE_081E0007B4D9DFCB , RUST_08F970B6FC79EF61 , REFERENCE_08F970B6FC79EF61 , RUST_090C2407B5A469C1 , REFERENCE_090C2407B5A469C1 , RUST_0DA28819B59094E6 , REFERENCE_0DA28819B59094E6 , RUST_12397E6F4697C22B , REFERENCE_12397E6F4697C22B , RUST_14714995B8EB9273 , REFERENCE_14714995B8EB9273 , RUST_1542EFC538656162 , REFERENCE_1542EFC538656162 , RUST_19DBBE6370D1A1FA , REFERENCE_19DBBE6370D1A1FA , RUST_1A59463696FE990E , REFERENCE_1A59463696FE990E , RUST_1E7685ED4E7918D2 , REFERENCE_1E7685ED4E7918D2 , RUST_1F0D9E921B510140 , REFERENCE_1F0D9E921B510140 , RUST_236E97B503EC1D58 , REFERENCE_236E97B503EC1D58] , } , } ,);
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
