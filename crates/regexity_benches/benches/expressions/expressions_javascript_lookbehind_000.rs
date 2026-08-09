//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_lookbehind_000";
regexity::regex!(
    Native0,
    "(?:^|\\s|(?<=,))(?<url>[\\w-]+\\([^)]*\\)|\"[^\"]*\"|'[^']*'|[^,]\\S*[^,])\\s*(?:\\s(?<descriptor>\\w[^,]+))?(?:,|$)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?<!(?<!\\.\\.)\\.)\\bimport\\s*\\((\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*')\\)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?<!:?class|className)=['\"]$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?<!@import\\s+)(?<=^|[^\\w\\-\\u0080-\\uffff])url\\((\\s*('[^']+'|\"[^\"]+\")\\s*|(?:\\\\.|[^'\")\\\\])+)\\)",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?<!@import\\s+)(?<=^|[^\\w\\-\\u0080-\\uffff])url\\((\\s*('[^']+'|\"[^\"]+\")\\s*|[^'\")]+)\\)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?<!@import\\s+)url\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?<![?#].*)\\.wasm$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?<![?#].*)\\.wasm\\?init", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?<![[`])#(\\d{4,})", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?<![[`])@([\\w-]+)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?<!\\/)\\/+$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?<!\\/\\/.*)(?<=^|;|\\*\\/)\\s*import(?!\\s+type)(?:[\\w*{}\\n\\r\\t, ]+from)?\\s*(\"[^\"]+\"|'[^']+')\\s*(?=$|;|\\/\\/|\\/\\*)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?<!\\0)#", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<!\\\\)\"", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<!\\\\)(?:\\\\\\\\)*(?:&NewLine;|&#0*10;|&#[Xx]0*[Aa];)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?<!\\\\)(\\\\*)\\$\\{([^${}?]+)(\\?)?\\}",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?<!\\\\)\\$\\{([^{}]+)\\}|(?<!\\\\)\\$([a-z_]\\w*)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?<!\\\\)\\*(.+)(?<!\\\\)\\*|(?<!\\\\)_(.+)(?<!\\\\)_",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?<!\\\\)\\\\", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?<!\\\\)\\\\*(\\$\\{|`)", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?<!\\\\)\\\\\\.", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(?<!^)([A-Z])([a-z])", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(?<!^| ) (?! |$)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(?<!`)\\[(.*?)\\]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?<=: )interface extends (?<type>\\w+)(?= \\{)",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?<=\\n)(?<indention>[ {2}]+)\\+",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?<=\\n)(?<indention>[ {2}]+)\\[(?<type>string)\\](?=: )",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?<=^ +)at.*", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?<=^\\\\+).$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?<=^|[^\\w\\-\\u0080-\\uffff])data-uri\\((\\s*('[^']+'|\"[^\"]+\")\\s*|[^'\")]+)\\)",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "(?<=^|\\n)\\n{2,}", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?<=image-set\\()((?:[\\w-]{1,256}\\([^)]*\\)|[^)])*)(?=\\))",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1077usize,
        id: "220fa310cddbad05",
        pattern: "(?:^|\\s|(?<=,))(?<url>[\\w-]+\\([^)]*\\)|\"[^\"]*\"|'[^']*'|[^,]\\S*[^,])\\s*(?:\\s(?<descriptor>\\w[^,]+))?(?:,|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
        dialect: "javascript",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:^|\\s|(?<=,))(?<url>[\\w-]+\\([^)]*\\)|\"[^\"]*\"|'[^']*'|[^,]\\S*[^,])\\s*(?:\\s(?<descriptor>\\w[^,]+))?(?:,|$)\n            ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1129usize,
        id: "8bdc64b38ba821e9",
        pattern: "(?<!(?<!\\.\\.)\\.)\\bimport\\s*\\((\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*')\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
        dialect: "javascript",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!(?<!\\.\\.)\\.)\\bimport\\s*\\((\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*')\\)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1134usize,
        id: "93655d6fce295996",
        pattern: "(?<!:?class|className)=['\"]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
        dialect: "javascript",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!:?class|className)=['\"]$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1138usize,
        id: "c223fffb89e29b21",
        pattern: "(?<!@import\\s+)(?<=^|[^\\w\\-\\u0080-\\uffff])url\\((\\s*('[^']+'|\"[^\"]+\")\\s*|(?:\\\\.|[^'\")\\\\])+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
        dialect: "javascript",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!@import\\s+)(?<=^|[^\\w\\-\\u0080-\\uffff])url\\((\\s*('[^']+'|\"[^\"]+\")\\s*|(?:\\\\.|[^'\")\\\\])+)\\)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1139usize,
        id: "35245d2607f4d6b7",
        pattern: "(?<!@import\\s+)(?<=^|[^\\w\\-\\u0080-\\uffff])url\\((\\s*('[^']+'|\"[^\"]+\")\\s*|[^'\")]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
        dialect: "javascript",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!@import\\s+)(?<=^|[^\\w\\-\\u0080-\\uffff])url\\((\\s*('[^']+'|\"[^\"]+\")\\s*|[^'\")]+)\\)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1140usize,
        id: "e9209c310df44f16",
        pattern: "(?<!@import\\s+)url\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-config-alias/index.ts",
        dialect: "javascript",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!@import\\s+)url\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1147usize,
        id: "05de3560fcb0c752",
        pattern: "(?<![?#].*)\\.wasm$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/wasm.ts",
        dialect: "javascript",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![?#].*)\\.wasm$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1148usize,
        id: "c4311119271c0479",
        pattern: "(?<![?#].*)\\.wasm\\?init",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/wasm.ts",
        dialect: "javascript",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![?#].*)\\.wasm\\?init\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1150usize,
        id: "f98ca7c837304b7d",
        pattern: "(?<![[`])#(\\d{4,})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
        dialect: "javascript",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![[`])#(\\d{4,})\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1151usize,
        id: "06a51eb211e0f825",
        pattern: "(?<![[`])@([\\w-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
        dialect: "javascript",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![[`])@([\\w-]+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1169usize,
        id: "69ebfe556ef3216f",
        pattern: "(?<!\\/)\\/+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/explain.js",
        dialect: "javascript",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\/)\\/+$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1170usize,
        id: "565208019098ab16",
        pattern: "(?<!\\/\\/.*)(?<=^|;|\\*\\/)\\s*import(?!\\s+type)(?:[\\w*{}\\n\\r\\t, ]+from)?\\s*(\"[^\"]+\"|'[^']+')\\s*(?=$|;|\\/\\/|\\/\\*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
        dialect: "javascript",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\/\\/.*)(?<=^|;|\\*\\/)\\s*import(?!\\s+type)(?:[\\w*{}\\n\\r\\t, ]+from)?\\s*(\"[^\"]+\"|'[^']+')\\s*(?=$|;|\\/\\/|\\/\\*)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1171usize,
        id: "bc6fb83119d979f7",
        pattern: "(?<!\\0)#",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
        dialect: "javascript",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\0)#\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1173usize,
        id: "3990db31f1b93da8",
        pattern: "(?<!\\\\)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
        dialect: "javascript",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\"\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1177usize,
        id: "714e0ded7dc7b02c",
        pattern: "(?<!\\\\)(?:\\\\\\\\)*(?:&NewLine;|&#0*10;|&#[Xx]0*[Aa];)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities/get-blockquote-raw-text.js",
        dialect: "javascript",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)(?:\\\\\\\\)*(?:&NewLine;|&#0*10;|&#[Xx]0*[Aa];)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1183usize,
        id: "036c48db3fced509",
        pattern: "(?<!\\\\)(\\\\*)\\$\\{([^${}?]+)(\\?)?\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/env-replace.js",
        dialect: "javascript",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)(\\\\*)\\$\\{([^${}?]+)(\\?)?\\}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1198usize,
        id: "42a84cf0a5de3f80",
        pattern: "(?<!\\\\)\\$\\{([^{}]+)\\}|(?<!\\\\)\\$([a-z_]\\w*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
        dialect: "javascript",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\\$\\{([^{}]+)\\}|(?<!\\\\)\\$([a-z_]\\w*)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1199usize,
        id: "58e5b3e9ffab1775",
        pattern: "(?<!\\\\)\\*(.+)(?<!\\\\)\\*|(?<!\\\\)_(.+)(?<!\\\\)_",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/markdown-ansi/src/markdown-ansi.js",
        dialect: "javascript",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\\*(.+)(?<!\\\\)\\*|(?<!\\\\)_(.+)(?<!\\\\)_\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1200usize,
        id: "8a916dddbdebbd2a",
        pattern: "(?<!\\\\)\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/markdown-ansi/src/markdown-ansi.js",
        dialect: "javascript",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\\\\\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1201usize,
        id: "a544dcb0ad50fce8",
        pattern: "(?<!\\\\)\\\\*(\\$\\{|`)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/prefer-template.js",
        dialect: "javascript",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\\\\*(\\$\\{|`)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1202usize,
        id: "2750e1c2eead4144",
        pattern: "(?<!\\\\)\\\\\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/define.ts",
        dialect: "javascript",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!\\\\)\\\\\\.\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1213usize,
        id: "3c1215facc8676dc",
        pattern: "(?<!^)([A-Z])([a-z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/helpers.js",
        dialect: "javascript",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!^)([A-Z])([a-z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1216usize,
        id: "92229a3e22d99eed",
        pattern: "(?<!^| ) (?! |$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/utilities.js",
        dialect: "javascript",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!^| ) (?! |$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1218usize,
        id: "795371d27a2f6b60",
        pattern: "(?<!`)\\[(.*?)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/dotnetXmlDocumentation.js",
        dialect: "javascript",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<!`)\\[(.*?)\\]\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1233usize,
        id: "9fdc1a75e281eaa0",
        pattern: "(?<=: )interface extends (?<type>\\w+)(?= \\{)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/generate-flow-estree-type-definition.js",
        dialect: "javascript",
        native: Some(native_count_24),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=: )interface extends (?<type>\\w+)(?= \\{)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 1264usize,
        id: "c7510d97d213b888",
        pattern: "(?<=\\n)(?<indention>[ {2}]+)\\+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/generate-flow-estree-type-definition.js",
        dialect: "javascript",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\n)(?<indention>[ {2}]+)\\+\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1265usize,
        id: "4a5bb0550846482f",
        pattern: "(?<=\\n)(?<indention>[ {2}]+)\\[(?<type>string)\\](?=: )",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/generate-flow-estree-type-definition.js",
        dialect: "javascript",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=\\n)(?<indention>[ {2}]+)\\[(?<type>string)\\](?=: )\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1276usize,
        id: "21f460d3c4bc31ac",
        pattern: "(?<=^ +)at.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-pnp/sources/loader/makeApi.ts",
        dialect: "javascript",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^ +)at.*\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1283usize,
        id: "bfdb38fcd2c62d0d",
        pattern: "(?<=^\\\\+).$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-misleading-character-class.js",
        dialect: "javascript",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^\\\\+).$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1289usize,
        id: "28176171d2b97433",
        pattern: "(?<=^|[^\\w\\-\\u0080-\\uffff])data-uri\\((\\s*('[^']+'|\"[^\"]+\")\\s*|[^'\")]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
        dialect: "javascript",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|[^\\w\\-\\u0080-\\uffff])data-uri\\((\\s*('[^']+'|\"[^\"]+\")\\s*|[^'\")]+)\\)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 1290usize,
        id: "81b50933c3f63286",
        pattern: "(?<=^|\\n)\\n{2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/update-readme.js",
        dialect: "javascript",
        native: Some(native_count_30),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=^|\\n)\\n{2,}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 1303usize,
        id: "7f5d1baa829faa10",
        pattern: "(?<=image-set\\()((?:[\\w-]{1,256}\\([^)]*\\)|[^)])*)(?=\\))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
        dialect: "javascript",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<=image-set\\()((?:[\\w-]{1,256}\\([^)]*\\)|[^)])*)(?=\\))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_220fa310cddbad05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_220FA310CDDBAD05,
        GROUP_NAME,
        "count_javascript_s_url_w_s_220fa310cddbad05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_220fa310cddbad05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_220fa310cddbad05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_220fa310cddbad05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_220fa310cddbad05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_220fa310cddbad05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_220fa310cddbad05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_220fa310cddbad05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_220fa310cddbad05)]
    #[bench::space_run(args = (8usize), setup = setup_native_220fa310cddbad05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_220fa310cddbad05)]
    #[bench::alternating(args = (10usize), setup = setup_native_220fa310cddbad05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_220fa310cddbad05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_220fa310cddbad05)]
    fn native_220fa310cddbad05(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_220fa310cddbad05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bdc64b38ba821e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BDC64B38BA821E9,
        GROUP_NAME,
        "count_javascript_bimport_s_8bdc64b38ba821e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bdc64b38ba821e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bdc64b38ba821e9)]
    fn native_8bdc64b38ba821e9(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bdc64b38ba821e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93655d6fce295996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93655D6FCE295996,
        GROUP_NAME,
        "count_javascript_class_classname_93655d6fce295996"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93655d6fce295996)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93655d6fce295996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93655d6fce295996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93655d6fce295996)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93655d6fce295996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93655d6fce295996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93655d6fce295996)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93655d6fce295996)]
    #[bench::space_run(args = (8usize), setup = setup_native_93655d6fce295996)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93655d6fce295996)]
    #[bench::alternating(args = (10usize), setup = setup_native_93655d6fce295996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93655d6fce295996)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93655d6fce295996)]
    fn native_93655d6fce295996(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93655d6fce295996"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c223fffb89e29b21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C223FFFB89E29B21,
        GROUP_NAME,
        "count_javascript_import_s_w_u0080_c223fffb89e29b21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::space_run(args = (8usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::alternating(args = (10usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c223fffb89e29b21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c223fffb89e29b21)]
    fn native_c223fffb89e29b21(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c223fffb89e29b21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35245d2607f4d6b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35245D2607F4D6B7,
        GROUP_NAME,
        "count_javascript_import_s_w_u0080_35245d2607f4d6b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35245d2607f4d6b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35245d2607f4d6b7)]
    fn native_35245d2607f4d6b7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35245d2607f4d6b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9209c310df44f16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9209C310DF44F16,
        GROUP_NAME,
        "count_javascript_import_s_url_s_e9209c310df44f16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9209c310df44f16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9209c310df44f16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9209c310df44f16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9209c310df44f16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9209c310df44f16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9209c310df44f16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9209c310df44f16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9209c310df44f16)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9209c310df44f16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9209c310df44f16)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9209c310df44f16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9209c310df44f16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9209c310df44f16)]
    fn native_e9209c310df44f16(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9209c310df44f16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05de3560fcb0c752(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05DE3560FCB0C752,
        GROUP_NAME,
        "count_javascript_wasm_05de3560fcb0c752"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::space_run(args = (8usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::alternating(args = (10usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05de3560fcb0c752)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05de3560fcb0c752)]
    fn native_05de3560fcb0c752(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05de3560fcb0c752"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4311119271c0479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4311119271C0479,
        GROUP_NAME,
        "count_javascript_wasm_init_c4311119271c0479"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4311119271c0479)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4311119271c0479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4311119271c0479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4311119271c0479)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4311119271c0479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4311119271c0479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4311119271c0479)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4311119271c0479)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4311119271c0479)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4311119271c0479)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4311119271c0479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4311119271c0479)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4311119271c0479)]
    fn native_c4311119271c0479(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4311119271c0479"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f98ca7c837304b7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F98CA7C837304B7D,
        GROUP_NAME,
        "count_javascript_d_4_f98ca7c837304b7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f98ca7c837304b7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f98ca7c837304b7d)]
    fn native_f98ca7c837304b7d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f98ca7c837304b7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06a51eb211e0f825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06A51EB211E0F825,
        GROUP_NAME,
        "count_javascript_w_06a51eb211e0f825"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::space_run(args = (8usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::alternating(args = (10usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06a51eb211e0f825)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06a51eb211e0f825)]
    fn native_06a51eb211e0f825(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06a51eb211e0f825"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69ebfe556ef3216f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69EBFE556EF3216F,
        GROUP_NAME,
        "count_javascript_pattern_69ebfe556ef3216f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::space_run(args = (8usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::alternating(args = (10usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69ebfe556ef3216f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69ebfe556ef3216f)]
    fn native_69ebfe556ef3216f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69ebfe556ef3216f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_565208019098ab16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_565208019098AB16,
        GROUP_NAME,
        "count_javascript_s_import_s_type_565208019098ab16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_565208019098ab16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_565208019098ab16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_565208019098ab16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_565208019098ab16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_565208019098ab16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_565208019098ab16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_565208019098ab16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_565208019098ab16)]
    #[bench::space_run(args = (8usize), setup = setup_native_565208019098ab16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_565208019098ab16)]
    #[bench::alternating(args = (10usize), setup = setup_native_565208019098ab16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_565208019098ab16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_565208019098ab16)]
    fn native_565208019098ab16(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_565208019098ab16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc6fb83119d979f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC6FB83119D979F7,
        GROUP_NAME,
        "count_javascript_0_bc6fb83119d979f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc6fb83119d979f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc6fb83119d979f7)]
    fn native_bc6fb83119d979f7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc6fb83119d979f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3990db31f1b93da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3990DB31F1B93DA8,
        GROUP_NAME,
        "count_javascript_pattern_3990db31f1b93da8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3990db31f1b93da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3990db31f1b93da8)]
    fn native_3990db31f1b93da8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3990db31f1b93da8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_714e0ded7dc7b02c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_714E0DED7DC7B02C,
        GROUP_NAME,
        "count_javascript_newline_0_10_xx_714e0ded7dc7b02c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::space_run(args = (8usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::alternating(args = (10usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_714e0ded7dc7b02c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_714e0ded7dc7b02c)]
    fn native_714e0ded7dc7b02c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_714e0ded7dc7b02c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_036c48db3fced509(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_036C48DB3FCED509,
        GROUP_NAME,
        "count_javascript_pattern_036c48db3fced509"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_036c48db3fced509)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_036c48db3fced509)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_036c48db3fced509)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_036c48db3fced509)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_036c48db3fced509)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_036c48db3fced509)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_036c48db3fced509)]
    #[bench::zero_run(args = (7usize), setup = setup_native_036c48db3fced509)]
    #[bench::space_run(args = (8usize), setup = setup_native_036c48db3fced509)]
    #[bench::newline_run(args = (9usize), setup = setup_native_036c48db3fced509)]
    #[bench::alternating(args = (10usize), setup = setup_native_036c48db3fced509)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_036c48db3fced509)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_036c48db3fced509)]
    fn native_036c48db3fced509(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_036c48db3fced509"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42a84cf0a5de3f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42A84CF0A5DE3F80,
        GROUP_NAME,
        "count_javascript_a_z_w_42a84cf0a5de3f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::space_run(args = (8usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::alternating(args = (10usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42a84cf0a5de3f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42a84cf0a5de3f80)]
    fn native_42a84cf0a5de3f80(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42a84cf0a5de3f80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58e5b3e9ffab1775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58E5B3E9FFAB1775,
        GROUP_NAME,
        "count_javascript_pattern_58e5b3e9ffab1775"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::space_run(args = (8usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::alternating(args = (10usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58e5b3e9ffab1775)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58e5b3e9ffab1775)]
    fn native_58e5b3e9ffab1775(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58e5b3e9ffab1775"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a916dddbdebbd2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A916DDDBDEBBD2A,
        GROUP_NAME,
        "count_javascript_pattern_8a916dddbdebbd2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a916dddbdebbd2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a916dddbdebbd2a)]
    fn native_8a916dddbdebbd2a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a916dddbdebbd2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a544dcb0ad50fce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A544DCB0AD50FCE8,
        GROUP_NAME,
        "count_javascript_pattern_a544dcb0ad50fce8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a544dcb0ad50fce8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a544dcb0ad50fce8)]
    fn native_a544dcb0ad50fce8(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a544dcb0ad50fce8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2750e1c2eead4144(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2750E1C2EEAD4144,
        GROUP_NAME,
        "count_javascript_pattern_2750e1c2eead4144"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::space_run(args = (8usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::alternating(args = (10usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2750e1c2eead4144)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2750e1c2eead4144)]
    fn native_2750e1c2eead4144(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2750e1c2eead4144"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c1215facc8676dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C1215FACC8676DC,
        GROUP_NAME,
        "count_javascript_a_z_a_z_3c1215facc8676dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c1215facc8676dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c1215facc8676dc)]
    fn native_3c1215facc8676dc(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c1215facc8676dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92229a3e22d99eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92229A3E22D99EED,
        GROUP_NAME,
        "count_javascript_pattern_92229a3e22d99eed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::space_run(args = (8usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::alternating(args = (10usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92229a3e22d99eed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92229a3e22d99eed)]
    fn native_92229a3e22d99eed(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92229a3e22d99eed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_795371d27a2f6b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_795371D27A2F6B60,
        GROUP_NAME,
        "count_javascript_pattern_795371d27a2f6b60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::space_run(args = (8usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::alternating(args = (10usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_795371d27a2f6b60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_795371d27a2f6b60)]
    fn native_795371d27a2f6b60(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_795371d27a2f6b60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fdc1a75e281eaa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FDC1A75E281EAA0,
        GROUP_NAME,
        "count_javascript_interface_extends_type_w_9fdc1a75e281eaa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fdc1a75e281eaa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fdc1a75e281eaa0)]
    fn native_9fdc1a75e281eaa0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fdc1a75e281eaa0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7510d97d213b888(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7510D97D213B888,
        GROUP_NAME,
        "count_javascript_n_indention_2_c7510d97d213b888"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7510d97d213b888)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7510d97d213b888)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7510d97d213b888)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7510d97d213b888)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7510d97d213b888)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7510d97d213b888)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7510d97d213b888)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7510d97d213b888)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7510d97d213b888)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7510d97d213b888)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7510d97d213b888)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7510d97d213b888)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7510d97d213b888)]
    fn native_c7510d97d213b888(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7510d97d213b888"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a5bb0550846482f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A5BB0550846482F,
        GROUP_NAME,
        "count_javascript_n_indention_2_type_4a5bb0550846482f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a5bb0550846482f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a5bb0550846482f)]
    fn native_4a5bb0550846482f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a5bb0550846482f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21f460d3c4bc31ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21F460D3C4BC31AC,
        GROUP_NAME,
        "count_javascript_at_21f460d3c4bc31ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21f460d3c4bc31ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21f460d3c4bc31ac)]
    fn native_21f460d3c4bc31ac(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21f460d3c4bc31ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfdb38fcd2c62d0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFDB38FCD2C62D0D,
        GROUP_NAME,
        "count_javascript_pattern_bfdb38fcd2c62d0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfdb38fcd2c62d0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfdb38fcd2c62d0d)]
    fn native_bfdb38fcd2c62d0d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfdb38fcd2c62d0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28176171d2b97433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28176171D2B97433,
        GROUP_NAME,
        "count_javascript_w_u0080_uffff_data_28176171d2b97433"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28176171d2b97433)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28176171d2b97433)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28176171d2b97433)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28176171d2b97433)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28176171d2b97433)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28176171d2b97433)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28176171d2b97433)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28176171d2b97433)]
    #[bench::space_run(args = (8usize), setup = setup_native_28176171d2b97433)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28176171d2b97433)]
    #[bench::alternating(args = (10usize), setup = setup_native_28176171d2b97433)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28176171d2b97433)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28176171d2b97433)]
    fn native_28176171d2b97433(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28176171d2b97433"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81b50933c3f63286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81B50933C3F63286,
        GROUP_NAME,
        "count_javascript_n_n_2_81b50933c3f63286"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81b50933c3f63286)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81b50933c3f63286)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81b50933c3f63286)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81b50933c3f63286)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81b50933c3f63286)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81b50933c3f63286)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81b50933c3f63286)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81b50933c3f63286)]
    #[bench::space_run(args = (8usize), setup = setup_native_81b50933c3f63286)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81b50933c3f63286)]
    #[bench::alternating(args = (10usize), setup = setup_native_81b50933c3f63286)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81b50933c3f63286)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81b50933c3f63286)]
    fn native_81b50933c3f63286(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81b50933c3f63286"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f5d1baa829faa10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F5D1BAA829FAA10,
        GROUP_NAME,
        "count_javascript_image_set_w_1_7f5d1baa829faa10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f5d1baa829faa10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f5d1baa829faa10)]
    fn native_7f5d1baa829faa10(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f5d1baa829faa10"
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
                criterion::BenchmarkId::new(NATIVE_220FA310CDDBAD05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_220fa310cddbad05(regime);
                    bencher.iter(|| native_220fa310cddbad05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BDC64B38BA821E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bdc64b38ba821e9(regime);
                    bencher.iter(|| native_8bdc64b38ba821e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93655D6FCE295996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93655d6fce295996(regime);
                    bencher.iter(|| native_93655d6fce295996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C223FFFB89E29B21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c223fffb89e29b21(regime);
                    bencher.iter(|| native_c223fffb89e29b21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35245D2607F4D6B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35245d2607f4d6b7(regime);
                    bencher.iter(|| native_35245d2607f4d6b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9209C310DF44F16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9209c310df44f16(regime);
                    bencher.iter(|| native_e9209c310df44f16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05DE3560FCB0C752.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05de3560fcb0c752(regime);
                    bencher.iter(|| native_05de3560fcb0c752(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4311119271C0479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4311119271c0479(regime);
                    bencher.iter(|| native_c4311119271c0479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F98CA7C837304B7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f98ca7c837304b7d(regime);
                    bencher.iter(|| native_f98ca7c837304b7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06A51EB211E0F825.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06a51eb211e0f825(regime);
                    bencher.iter(|| native_06a51eb211e0f825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69EBFE556EF3216F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69ebfe556ef3216f(regime);
                    bencher.iter(|| native_69ebfe556ef3216f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_565208019098AB16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_565208019098ab16(regime);
                    bencher.iter(|| native_565208019098ab16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC6FB83119D979F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc6fb83119d979f7(regime);
                    bencher.iter(|| native_bc6fb83119d979f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3990DB31F1B93DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3990db31f1b93da8(regime);
                    bencher.iter(|| native_3990db31f1b93da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_714E0DED7DC7B02C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_714e0ded7dc7b02c(regime);
                    bencher.iter(|| native_714e0ded7dc7b02c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_036C48DB3FCED509.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_036c48db3fced509(regime);
                    bencher.iter(|| native_036c48db3fced509(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42A84CF0A5DE3F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42a84cf0a5de3f80(regime);
                    bencher.iter(|| native_42a84cf0a5de3f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58E5B3E9FFAB1775.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58e5b3e9ffab1775(regime);
                    bencher.iter(|| native_58e5b3e9ffab1775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A916DDDBDEBBD2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a916dddbdebbd2a(regime);
                    bencher.iter(|| native_8a916dddbdebbd2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A544DCB0AD50FCE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a544dcb0ad50fce8(regime);
                    bencher.iter(|| native_a544dcb0ad50fce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2750E1C2EEAD4144.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2750e1c2eead4144(regime);
                    bencher.iter(|| native_2750e1c2eead4144(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C1215FACC8676DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c1215facc8676dc(regime);
                    bencher.iter(|| native_3c1215facc8676dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92229A3E22D99EED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92229a3e22d99eed(regime);
                    bencher.iter(|| native_92229a3e22d99eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_795371D27A2F6B60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_795371d27a2f6b60(regime);
                    bencher.iter(|| native_795371d27a2f6b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FDC1A75E281EAA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fdc1a75e281eaa0(regime);
                    bencher.iter(|| native_9fdc1a75e281eaa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7510D97D213B888.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7510d97d213b888(regime);
                    bencher.iter(|| native_c7510d97d213b888(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A5BB0550846482F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a5bb0550846482f(regime);
                    bencher.iter(|| native_4a5bb0550846482f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21F460D3C4BC31AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21f460d3c4bc31ac(regime);
                    bencher.iter(|| native_21f460d3c4bc31ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFDB38FCD2C62D0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfdb38fcd2c62d0d(regime);
                    bencher.iter(|| native_bfdb38fcd2c62d0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28176171D2B97433.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28176171d2b97433(regime);
                    bencher.iter(|| native_28176171d2b97433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81B50933C3F63286.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81b50933c3f63286(regime);
                    bencher.iter(|| native_81b50933c3f63286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F5D1BAA829FAA10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f5d1baa829faa10(regime);
                    bencher.iter(|| native_7f5d1baa829faa10(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_220FA310CDDBAD05 , NATIVE_8BDC64B38BA821E9 , NATIVE_93655D6FCE295996 , NATIVE_C223FFFB89E29B21 , NATIVE_35245D2607F4D6B7 , NATIVE_E9209C310DF44F16 , NATIVE_05DE3560FCB0C752 , NATIVE_C4311119271C0479 , NATIVE_F98CA7C837304B7D , NATIVE_06A51EB211E0F825 , NATIVE_69EBFE556EF3216F , NATIVE_565208019098AB16 , NATIVE_BC6FB83119D979F7 , NATIVE_3990DB31F1B93DA8 , NATIVE_714E0DED7DC7B02C , NATIVE_036C48DB3FCED509 , NATIVE_42A84CF0A5DE3F80 , NATIVE_58E5B3E9FFAB1775 , NATIVE_8A916DDDBDEBBD2A , NATIVE_A544DCB0AD50FCE8 , NATIVE_2750E1C2EEAD4144 , NATIVE_3C1215FACC8676DC , NATIVE_92229A3E22D99EED , NATIVE_795371D27A2F6B60 , NATIVE_9FDC1A75E281EAA0 , NATIVE_C7510D97D213B888 , NATIVE_4A5BB0550846482F , NATIVE_21F460D3C4BC31AC , NATIVE_BFDB38FCD2C62D0D , NATIVE_28176171D2B97433 , NATIVE_81B50933C3F63286 , NATIVE_7F5D1BAA829FAA10] , } , } ,);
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
