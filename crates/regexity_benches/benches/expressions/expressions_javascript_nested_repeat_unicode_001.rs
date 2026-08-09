//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_001";
regexity::regex!(
    Native0,
    "\\/\\*[^*]*\\*+([^/*][^*]*\\*+)*\\/",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\/\\*[^*]*\\*+([^/*][^*]*\\*+)*\\/", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\/\\*[^*]*\\*+(?:[^/*][^*]*\\*+)*\\/",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\/\\*[^*]*\\*+(?:[^/*][^*]*\\*+)*\\/",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "var version\\s*=\\s*\"(\\d+\\.\\d+\\.\\d+)(-[^\"]+)?\"",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "var version\\s*=\\s*\"(\\d+\\.\\d+\\.\\d+)(-[^\"]+)?\"",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?:\\{(?:\\{(?:\\{[^{}]*\\}|[^{}])*\\}|[^{}])*\\})",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?:\\{(?:\\{(?:\\{[^{}]*\\}|[^{}])*\\}|[^{}])*\\})",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<\\/textarea(\\s[^>]*)?>", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<\\/textarea(\\s[^>]*)?>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\[IMPROVEMENT(:(\\d+))?\\]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\[IMPROVEMENT(:(\\d+))?\\]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "workspace:([\\^~*]|>=|>|<=|<)?((\\d+|[xX*])(\\.(\\d+|[xX*])){0,2})?",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "workspace:([\\^~*]|>=|>|<=|<)?((\\d+|[xX*])(\\.(\\d+|[xX*])){0,2})?",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "<style(?:\\s.*?)?>.*?<\\/style>",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "<style(?:\\s.*?)?>.*?<\\/style>", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "<script(?:\\s.*?)?>.*?<\\/script>",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "<script(?:\\s.*?)?>.*?<\\/script>", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "@@webpackFullHash(?:-(\\d+))?@@",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "@@webpackFullHash(?:-(\\d+))?@@", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\{(?:\\n\\/\\* \\[wrapped with .+\\] \\*\\/)?\\n?",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\{(?:\\n\\/\\* \\[wrapped with .+\\] \\*\\/)?\\n?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\}\\)\\((?:this,\\s*)?function\\([^()]*\\)\\s*\\{(?:\\s*\"use strict\";)?",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\}\\)\\((?:this,\\s*)?function\\([^()]*\\)\\s*\\{(?:\\s*\"use strict\";)?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "<\\/?(?:[\\w.:-]+(?:<S>+(?:[\\w.:$-]+(?:=(?:\"(?:\\\\[\\s\\S]|[^\\\\\"])*\"|'(?:\\\\[\\s\\S]|[^\\\\'])*'|[^\\s{'\"/>=]+|<BRACES>))?|<SPREAD>))*<S>*\\/?)?>",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "<\\/?(?:[\\w.:-]+(?:<S>+(?:[\\w.:$-]+(?:=(?:\"(?:\\\\[\\s\\S]|[^\\\\\"])*\"|'(?:\\\\[\\s\\S]|[^\\\\'])*'|[^\\s{'\"/>=]+|<BRACES>))?|<SPREAD>))*<S>*\\/?)?>",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\[(?:full|chunk|content)?hash(?::[^\\]]+)?\\]",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\[(?:full|chunk|content)?hash(?::[^\\]]+)?\\]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "data:(?:application|text)\\/json;(?:charset[:=]\\S+?;)?base64,(\\S*)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "data:(?:application|text)\\/json;(?:charset[:=]\\S+?;)?base64,(\\S*)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?:\\d*\\.\\d+|\\d+\\.?)(?:e[+-]?\\d+)?",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?:\\d*\\.\\d+|\\d+\\.?)(?:e[+-]?\\d+)?",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:\\d*\\.\\d+|\\d+)(?:e[+-]?\\d+)?(%|[a-z]+)?",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:\\d*\\.\\d+|\\d+)(?:e[+-]?\\d+)?(%|[a-z]+)?",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?:\\.(WC+)(?:\\[(.+)\\])?)?",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?:\\.(WC+)(?:\\[(.+)\\])?)?", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(\\x1b\\[(\\d+(;\\d+)*)m)|([^\\x1b]+)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(\\x1b\\[(\\d+(;\\d+)*)m)|([^\\x1b]+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "<!---->|<!---?[^>-](?:-?[^-])*-->",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "<!---->|<!---?[^>-](?:-?[^-])*-->", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 6853usize,
        id: "789e3b4a980645f7",
        pattern: "\\/\\*[^*]*\\*+([^/*][^*]*\\*+)*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-styles.ts",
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
        index: 6852usize,
        id: "ca2acf9e343a28cc",
        pattern: "\\/\\*[^*]*\\*+(?:[^/*][^*]*\\*+)*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 13877usize,
        id: "9821202995deda7d",
        pattern: "var version\\s*=\\s*\"(\\d+\\.\\d+\\.\\d+)(-[^\"]+)?\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 1025usize,
        id: "91f1776ac6b2dcb9",
        pattern: "(?:\\{(?:\\{(?:\\{[^{}]*\\}|[^{}])*\\}|[^{}])*\\})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 4331usize,
        id: "b926ec683ccfe85d",
        pattern: "<\\/textarea(\\s[^>]*)?>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 7387usize,
        id: "6dea50b6aeffd4e5",
        pattern: "\\[IMPROVEMENT(:(\\d+))?\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/utilities/changelog.js",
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
        index: 13916usize,
        id: "d81f0b2d4096de93",
        pattern: "workspace:([\\^~*]|>=|>|<=|<)?((\\d+|[xX*])(\\.(\\d+|[xX*])){0,2})?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/exportable-manifest/src/index.ts",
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
        index: 4468usize,
        id: "195f3c0b0b948236",
        pattern: "<style(?:\\s.*?)?>.*?<\\/style>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro/hmr.ts",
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
        index: 4452usize,
        id: "262a1754c88b8d36",
        pattern: "<script(?:\\s.*?)?>.*?<\\/script>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro/hmr.ts",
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
        index: 4545usize,
        id: "9af8d6cda10bf99b",
        pattern: "@@webpackFullHash(?:-(\\d+))?@@",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
        index: 8454usize,
        id: "5c7cbce8039f022c",
        pattern: "\\{(?:\\n\\/\\* \\[wrapped with .+\\] \\*\\/)?\\n?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 8559usize,
        id: "302aa894d29edb9a",
        pattern: "\\}\\)\\((?:this,\\s*)?function\\([^()]*\\)\\s*\\{(?:\\s*\"use strict\";)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/oxc.ts",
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
        index: 4321usize,
        id: "3cfb8d4b2f2ccf95",
        pattern: "<\\/?(?:[\\w.:-]+(?:<S>+(?:[\\w.:$-]+(?:=(?:\"(?:\\\\[\\s\\S]|[^\\\\\"])*\"|'(?:\\\\[\\s\\S]|[^\\\\'])*'|[^\\s{'\"/>=]+|<BRACES>))?|<SPREAD>))*<S>*\\/?)?>",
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
        index: 7329usize,
        id: "7601001724ed8f94",
        pattern: "\\[(?:full|chunk|content)?hash(?::[^\\]]+)?\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
        index: 13183usize,
        id: "48c549e059efe141",
        pattern: "data:(?:application|text)\\/json;(?:charset[:=]\\S+?;)?base64,(\\S*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/mapped_code.js",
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
        index: 1000usize,
        id: "668d3b8bd9b01c46",
        pattern: "(?:\\d*\\.\\d+|\\d+\\.?)(?:e[+-]?\\d+)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/misc.js",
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
        index: 999usize,
        id: "60718315416221a3",
        pattern: "(?:\\d*\\.\\d+|\\d+)(?:e[+-]?\\d+)?(%|[a-z]+)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 962usize,
        id: "4ed5cb5a2cb3e207",
        pattern: "(?:\\.(WC+)(?:\\[(.+)\\])?)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/animation/PropertyBinding.js",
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
        index: 2872usize,
        id: "6f4b632c30b4198b",
        pattern: "(\\x1b\\[(\\d+(;\\d+)*)m)|([^\\x1b]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/web/src/ansi2html.ts",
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
        index: 4204usize,
        id: "40b31672fb85af57",
        pattern: "<!---->|<!---?[^>-](?:-?[^-])*-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/parse/mdx.js",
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
];
mod measurements {
    use super::*;
    fn setup_rust_789e3b4a980645f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_789E3B4A980645F7,
        GROUP_NAME,
        "count_rust_pattern_789e3b4a980645f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_789e3b4a980645f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_789e3b4a980645f7)]
    fn rust_789e3b4a980645f7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_789e3b4a980645f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_789e3b4a980645f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_789E3B4A980645F7,
        GROUP_NAME,
        "count_rust_pattern_789e3b4a980645f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_789e3b4a980645f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_789e3b4a980645f7)]
    fn reference_789e3b4a980645f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_789e3b4a980645f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca2acf9e343a28cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA2ACF9E343A28CC,
        GROUP_NAME,
        "count_rust_pattern_ca2acf9e343a28cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca2acf9e343a28cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca2acf9e343a28cc)]
    fn rust_ca2acf9e343a28cc(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca2acf9e343a28cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca2acf9e343a28cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA2ACF9E343A28CC,
        GROUP_NAME,
        "count_rust_pattern_ca2acf9e343a28cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca2acf9e343a28cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca2acf9e343a28cc)]
    fn reference_ca2acf9e343a28cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca2acf9e343a28cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9821202995deda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9821202995DEDA7D,
        GROUP_NAME,
        "count_javascript_var_version_s_s_9821202995deda7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9821202995deda7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9821202995deda7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9821202995deda7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9821202995deda7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9821202995deda7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9821202995deda7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9821202995deda7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9821202995deda7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9821202995deda7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9821202995deda7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9821202995deda7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9821202995deda7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9821202995deda7d)]
    fn native_9821202995deda7d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9821202995deda7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9821202995deda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9821202995DEDA7D,
        GROUP_NAME,
        "count_rust_var_version_s_s_9821202995deda7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9821202995deda7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9821202995deda7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9821202995deda7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9821202995deda7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9821202995deda7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9821202995deda7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9821202995deda7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9821202995deda7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9821202995deda7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9821202995deda7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9821202995deda7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9821202995deda7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9821202995deda7d)]
    fn rust_9821202995deda7d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9821202995deda7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9821202995deda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9821202995DEDA7D,
        GROUP_NAME,
        "count_rust_var_version_s_s_9821202995deda7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9821202995deda7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9821202995deda7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9821202995deda7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9821202995deda7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9821202995deda7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9821202995deda7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9821202995deda7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9821202995deda7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9821202995deda7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9821202995deda7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9821202995deda7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9821202995deda7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9821202995deda7d)]
    fn reference_9821202995deda7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9821202995deda7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91f1776ac6b2dcb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91F1776AC6B2DCB9,
        GROUP_NAME,
        "count_rust_pattern_91f1776ac6b2dcb9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91f1776ac6b2dcb9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91f1776ac6b2dcb9)]
    fn rust_91f1776ac6b2dcb9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91f1776ac6b2dcb9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91f1776ac6b2dcb9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91F1776AC6B2DCB9,
        GROUP_NAME,
        "count_rust_pattern_91f1776ac6b2dcb9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91f1776ac6b2dcb9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91f1776ac6b2dcb9)]
    fn reference_91f1776ac6b2dcb9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91f1776ac6b2dcb9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b926ec683ccfe85d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B926EC683CCFE85D,
        GROUP_NAME,
        "count_javascript_textarea_s_b926ec683ccfe85d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b926ec683ccfe85d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b926ec683ccfe85d)]
    fn native_b926ec683ccfe85d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b926ec683ccfe85d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b926ec683ccfe85d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B926EC683CCFE85D,
        GROUP_NAME,
        "count_rust_textarea_s_b926ec683ccfe85d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b926ec683ccfe85d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b926ec683ccfe85d)]
    fn rust_b926ec683ccfe85d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b926ec683ccfe85d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b926ec683ccfe85d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B926EC683CCFE85D,
        GROUP_NAME,
        "count_rust_textarea_s_b926ec683ccfe85d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b926ec683ccfe85d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b926ec683ccfe85d)]
    fn reference_b926ec683ccfe85d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b926ec683ccfe85d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dea50b6aeffd4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DEA50B6AEFFD4E5,
        GROUP_NAME,
        "count_javascript_improvement_d_6dea50b6aeffd4e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dea50b6aeffd4e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dea50b6aeffd4e5)]
    fn native_6dea50b6aeffd4e5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dea50b6aeffd4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dea50b6aeffd4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DEA50B6AEFFD4E5,
        GROUP_NAME,
        "count_rust_improvement_d_6dea50b6aeffd4e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dea50b6aeffd4e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dea50b6aeffd4e5)]
    fn rust_6dea50b6aeffd4e5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dea50b6aeffd4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dea50b6aeffd4e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DEA50B6AEFFD4E5,
        GROUP_NAME,
        "count_rust_improvement_d_6dea50b6aeffd4e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dea50b6aeffd4e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dea50b6aeffd4e5)]
    fn reference_6dea50b6aeffd4e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dea50b6aeffd4e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d81f0b2d4096de93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D81F0B2D4096DE93,
        GROUP_NAME,
        "count_javascript_workspace_d_xx_d_d81f0b2d4096de93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::space_run(args = (8usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::alternating(args = (10usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d81f0b2d4096de93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d81f0b2d4096de93)]
    fn native_d81f0b2d4096de93(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d81f0b2d4096de93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d81f0b2d4096de93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D81F0B2D4096DE93,
        GROUP_NAME,
        "count_rust_workspace_d_xx_d_d81f0b2d4096de93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d81f0b2d4096de93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d81f0b2d4096de93)]
    fn rust_d81f0b2d4096de93(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d81f0b2d4096de93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d81f0b2d4096de93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D81F0B2D4096DE93,
        GROUP_NAME,
        "count_rust_workspace_d_xx_d_d81f0b2d4096de93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d81f0b2d4096de93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d81f0b2d4096de93)]
    fn reference_d81f0b2d4096de93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d81f0b2d4096de93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_195f3c0b0b948236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_195F3C0B0B948236,
        GROUP_NAME,
        "count_javascript_style_s_style_195f3c0b0b948236"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::zero_run(args = (7usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::space_run(args = (8usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::newline_run(args = (9usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::alternating(args = (10usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_195f3c0b0b948236)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_195f3c0b0b948236)]
    fn native_195f3c0b0b948236(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_195f3c0b0b948236"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_195f3c0b0b948236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_195F3C0B0B948236,
        GROUP_NAME,
        "count_rust_style_s_style_195f3c0b0b948236"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::space_run(args = (8usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::alternating(args = (10usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_195f3c0b0b948236)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_195f3c0b0b948236)]
    fn rust_195f3c0b0b948236(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_195f3c0b0b948236"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_195f3c0b0b948236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_195F3C0B0B948236,
        GROUP_NAME,
        "count_rust_style_s_style_195f3c0b0b948236"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_195f3c0b0b948236)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_195f3c0b0b948236)]
    fn reference_195f3c0b0b948236(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_195f3c0b0b948236"
        );
        std::hint::black_box(result)
    }
    fn setup_native_262a1754c88b8d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_262A1754C88B8D36,
        GROUP_NAME,
        "count_javascript_script_s_script_262a1754c88b8d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::space_run(args = (8usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::alternating(args = (10usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_262a1754c88b8d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_262a1754c88b8d36)]
    fn native_262a1754c88b8d36(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_262a1754c88b8d36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_262a1754c88b8d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_262A1754C88B8D36,
        GROUP_NAME,
        "count_rust_script_s_script_262a1754c88b8d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_262a1754c88b8d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_262a1754c88b8d36)]
    fn rust_262a1754c88b8d36(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_262a1754c88b8d36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_262a1754c88b8d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_262A1754C88B8D36,
        GROUP_NAME,
        "count_rust_script_s_script_262a1754c88b8d36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_262a1754c88b8d36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_262a1754c88b8d36)]
    fn reference_262a1754c88b8d36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_262a1754c88b8d36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9af8d6cda10bf99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AF8D6CDA10BF99B,
        GROUP_NAME,
        "count_javascript_webpackfullhash_d_9af8d6cda10bf99b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9af8d6cda10bf99b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9af8d6cda10bf99b)]
    fn native_9af8d6cda10bf99b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9af8d6cda10bf99b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9af8d6cda10bf99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AF8D6CDA10BF99B,
        GROUP_NAME,
        "count_rust_webpackfullhash_d_9af8d6cda10bf99b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9af8d6cda10bf99b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9af8d6cda10bf99b)]
    fn rust_9af8d6cda10bf99b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9af8d6cda10bf99b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9af8d6cda10bf99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AF8D6CDA10BF99B,
        GROUP_NAME,
        "count_rust_webpackfullhash_d_9af8d6cda10bf99b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9af8d6cda10bf99b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9af8d6cda10bf99b)]
    fn reference_9af8d6cda10bf99b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9af8d6cda10bf99b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c7cbce8039f022c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C7CBCE8039F022C,
        GROUP_NAME,
        "count_javascript_n_wrapped_with_n_5c7cbce8039f022c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c7cbce8039f022c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c7cbce8039f022c)]
    fn native_5c7cbce8039f022c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c7cbce8039f022c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c7cbce8039f022c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C7CBCE8039F022C,
        GROUP_NAME,
        "count_rust_n_wrapped_with_n_5c7cbce8039f022c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c7cbce8039f022c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c7cbce8039f022c)]
    fn rust_5c7cbce8039f022c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c7cbce8039f022c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c7cbce8039f022c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C7CBCE8039F022C,
        GROUP_NAME,
        "count_rust_n_wrapped_with_n_5c7cbce8039f022c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c7cbce8039f022c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c7cbce8039f022c)]
    fn reference_5c7cbce8039f022c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c7cbce8039f022c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_302aa894d29edb9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_302AA894D29EDB9A,
        GROUP_NAME,
        "count_javascript_this_s_function_s_302aa894d29edb9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_302aa894d29edb9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_302aa894d29edb9a)]
    fn native_302aa894d29edb9a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_302aa894d29edb9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_302aa894d29edb9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_302AA894D29EDB9A,
        GROUP_NAME,
        "count_rust_this_s_function_s_302aa894d29edb9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_302aa894d29edb9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_302aa894d29edb9a)]
    fn rust_302aa894d29edb9a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_302aa894d29edb9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_302aa894d29edb9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_302AA894D29EDB9A,
        GROUP_NAME,
        "count_rust_this_s_function_s_302aa894d29edb9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_302aa894d29edb9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_302aa894d29edb9a)]
    fn reference_302aa894d29edb9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_302aa894d29edb9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3cfb8d4b2f2ccf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CFB8D4B2F2CCF95,
        GROUP_NAME,
        "count_javascript_w_s_w_s_3cfb8d4b2f2ccf95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::space_run(args = (8usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::alternating(args = (10usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3cfb8d4b2f2ccf95)]
    fn native_3cfb8d4b2f2ccf95(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3cfb8d4b2f2ccf95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cfb8d4b2f2ccf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CFB8D4B2F2CCF95,
        GROUP_NAME,
        "count_rust_w_s_w_s_3cfb8d4b2f2ccf95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cfb8d4b2f2ccf95)]
    fn rust_3cfb8d4b2f2ccf95(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cfb8d4b2f2ccf95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cfb8d4b2f2ccf95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CFB8D4B2F2CCF95,
        GROUP_NAME,
        "count_rust_w_s_w_s_3cfb8d4b2f2ccf95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cfb8d4b2f2ccf95)]
    fn reference_3cfb8d4b2f2ccf95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cfb8d4b2f2ccf95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7601001724ed8f94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7601001724ED8F94,
        GROUP_NAME,
        "count_rust_full_chunk_content_hash_7601001724ed8f94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7601001724ed8f94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7601001724ed8f94)]
    fn rust_7601001724ed8f94(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7601001724ed8f94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7601001724ed8f94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7601001724ED8F94,
        GROUP_NAME,
        "count_rust_full_chunk_content_hash_7601001724ed8f94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7601001724ed8f94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7601001724ed8f94)]
    fn reference_7601001724ed8f94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7601001724ed8f94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48c549e059efe141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48C549E059EFE141,
        GROUP_NAME,
        "count_javascript_data_application_text_json_48c549e059efe141"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48c549e059efe141)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48c549e059efe141)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48c549e059efe141)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48c549e059efe141)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48c549e059efe141)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48c549e059efe141)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48c549e059efe141)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48c549e059efe141)]
    #[bench::space_run(args = (8usize), setup = setup_native_48c549e059efe141)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48c549e059efe141)]
    #[bench::alternating(args = (10usize), setup = setup_native_48c549e059efe141)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48c549e059efe141)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48c549e059efe141)]
    fn native_48c549e059efe141(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48c549e059efe141"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48c549e059efe141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48C549E059EFE141,
        GROUP_NAME,
        "count_rust_data_application_text_json_48c549e059efe141"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48c549e059efe141)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48c549e059efe141)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48c549e059efe141)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48c549e059efe141)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48c549e059efe141)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48c549e059efe141)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48c549e059efe141)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48c549e059efe141)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48c549e059efe141)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48c549e059efe141)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48c549e059efe141)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48c549e059efe141)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48c549e059efe141)]
    fn rust_48c549e059efe141(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48c549e059efe141"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48c549e059efe141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48C549E059EFE141,
        GROUP_NAME,
        "count_rust_data_application_text_json_48c549e059efe141"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48c549e059efe141)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48c549e059efe141)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48c549e059efe141)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48c549e059efe141)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48c549e059efe141)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48c549e059efe141)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48c549e059efe141)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48c549e059efe141)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48c549e059efe141)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48c549e059efe141)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48c549e059efe141)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48c549e059efe141)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48c549e059efe141)]
    fn reference_48c549e059efe141(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48c549e059efe141"
        );
        std::hint::black_box(result)
    }
    fn setup_native_668d3b8bd9b01c46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_668D3B8BD9B01C46,
        GROUP_NAME,
        "count_javascript_d_d_d_e_668d3b8bd9b01c46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::space_run(args = (8usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::alternating(args = (10usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_668d3b8bd9b01c46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_668d3b8bd9b01c46)]
    fn native_668d3b8bd9b01c46(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_668d3b8bd9b01c46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_668d3b8bd9b01c46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_668D3B8BD9B01C46,
        GROUP_NAME,
        "count_rust_d_d_d_e_668d3b8bd9b01c46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_668d3b8bd9b01c46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_668d3b8bd9b01c46)]
    fn rust_668d3b8bd9b01c46(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_668d3b8bd9b01c46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_668d3b8bd9b01c46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_668D3B8BD9B01C46,
        GROUP_NAME,
        "count_rust_d_d_d_e_668d3b8bd9b01c46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_668d3b8bd9b01c46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_668d3b8bd9b01c46)]
    fn reference_668d3b8bd9b01c46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_668d3b8bd9b01c46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60718315416221a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60718315416221A3,
        GROUP_NAME,
        "count_javascript_d_d_d_e_60718315416221a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60718315416221a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60718315416221a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60718315416221a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60718315416221a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60718315416221a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60718315416221a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60718315416221a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60718315416221a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_60718315416221a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60718315416221a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_60718315416221a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60718315416221a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60718315416221a3)]
    fn native_60718315416221a3(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60718315416221a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60718315416221a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60718315416221A3,
        GROUP_NAME,
        "count_rust_d_d_d_e_60718315416221a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60718315416221a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60718315416221a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60718315416221a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60718315416221a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60718315416221a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60718315416221a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60718315416221a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60718315416221a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60718315416221a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60718315416221a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60718315416221a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60718315416221a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60718315416221a3)]
    fn rust_60718315416221a3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60718315416221a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60718315416221a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60718315416221A3,
        GROUP_NAME,
        "count_rust_d_d_d_e_60718315416221a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60718315416221a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60718315416221a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60718315416221a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60718315416221a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60718315416221a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60718315416221a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60718315416221a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60718315416221a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60718315416221a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60718315416221a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60718315416221a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60718315416221a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60718315416221a3)]
    fn reference_60718315416221a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60718315416221a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ed5cb5a2cb3e207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4ED5CB5A2CB3E207,
        GROUP_NAME,
        "count_javascript_wc_4ed5cb5a2cb3e207"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ed5cb5a2cb3e207)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ed5cb5a2cb3e207)]
    fn native_4ed5cb5a2cb3e207(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ed5cb5a2cb3e207"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ed5cb5a2cb3e207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4ED5CB5A2CB3E207, GROUP_NAME, "count_rust_wc_4ed5cb5a2cb3e207")]
    #[bench::empty(args = (0usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ed5cb5a2cb3e207)]
    fn rust_4ed5cb5a2cb3e207(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ed5cb5a2cb3e207"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ed5cb5a2cb3e207(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4ED5CB5A2CB3E207,
        GROUP_NAME,
        "count_rust_wc_4ed5cb5a2cb3e207"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ed5cb5a2cb3e207)]
    fn reference_4ed5cb5a2cb3e207(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ed5cb5a2cb3e207"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f4b632c30b4198b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F4B632C30B4198B,
        GROUP_NAME,
        "count_javascript_x1b_d_d_m_6f4b632c30b4198b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f4b632c30b4198b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f4b632c30b4198b)]
    fn native_6f4b632c30b4198b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f4b632c30b4198b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f4b632c30b4198b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F4B632C30B4198B,
        GROUP_NAME,
        "count_rust_x1b_d_d_m_6f4b632c30b4198b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f4b632c30b4198b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f4b632c30b4198b)]
    fn rust_6f4b632c30b4198b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f4b632c30b4198b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f4b632c30b4198b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F4B632C30B4198B,
        GROUP_NAME,
        "count_rust_x1b_d_d_m_6f4b632c30b4198b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f4b632c30b4198b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f4b632c30b4198b)]
    fn reference_6f4b632c30b4198b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f4b632c30b4198b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40b31672fb85af57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40B31672FB85AF57,
        GROUP_NAME,
        "count_rust_pattern_40b31672fb85af57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40b31672fb85af57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40b31672fb85af57)]
    fn rust_40b31672fb85af57(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40b31672fb85af57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40b31672fb85af57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40B31672FB85AF57,
        GROUP_NAME,
        "count_rust_pattern_40b31672fb85af57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40b31672fb85af57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40b31672fb85af57)]
    fn reference_40b31672fb85af57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40b31672fb85af57"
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
                criterion::BenchmarkId::new(RUST_789E3B4A980645F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_789e3b4a980645f7(regime);
                    bencher.iter(|| rust_789e3b4a980645f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_789E3B4A980645F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_789e3b4a980645f7(regime);
                    bencher.iter(|| reference_789e3b4a980645f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA2ACF9E343A28CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca2acf9e343a28cc(regime);
                    bencher.iter(|| rust_ca2acf9e343a28cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA2ACF9E343A28CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca2acf9e343a28cc(regime);
                    bencher.iter(|| reference_ca2acf9e343a28cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9821202995DEDA7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9821202995deda7d(regime);
                    bencher.iter(|| native_9821202995deda7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9821202995DEDA7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9821202995deda7d(regime);
                    bencher.iter(|| rust_9821202995deda7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9821202995DEDA7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9821202995deda7d(regime);
                    bencher.iter(|| reference_9821202995deda7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91F1776AC6B2DCB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91f1776ac6b2dcb9(regime);
                    bencher.iter(|| rust_91f1776ac6b2dcb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91F1776AC6B2DCB9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91f1776ac6b2dcb9(regime);
                    bencher.iter(|| reference_91f1776ac6b2dcb9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B926EC683CCFE85D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b926ec683ccfe85d(regime);
                    bencher.iter(|| native_b926ec683ccfe85d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B926EC683CCFE85D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b926ec683ccfe85d(regime);
                    bencher.iter(|| rust_b926ec683ccfe85d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B926EC683CCFE85D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b926ec683ccfe85d(regime);
                    bencher.iter(|| reference_b926ec683ccfe85d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DEA50B6AEFFD4E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dea50b6aeffd4e5(regime);
                    bencher.iter(|| native_6dea50b6aeffd4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DEA50B6AEFFD4E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dea50b6aeffd4e5(regime);
                    bencher.iter(|| rust_6dea50b6aeffd4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DEA50B6AEFFD4E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dea50b6aeffd4e5(regime);
                    bencher.iter(|| reference_6dea50b6aeffd4e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D81F0B2D4096DE93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d81f0b2d4096de93(regime);
                    bencher.iter(|| native_d81f0b2d4096de93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D81F0B2D4096DE93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d81f0b2d4096de93(regime);
                    bencher.iter(|| rust_d81f0b2d4096de93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D81F0B2D4096DE93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d81f0b2d4096de93(regime);
                    bencher.iter(|| reference_d81f0b2d4096de93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_195F3C0B0B948236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_195f3c0b0b948236(regime);
                    bencher.iter(|| native_195f3c0b0b948236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_195F3C0B0B948236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_195f3c0b0b948236(regime);
                    bencher.iter(|| rust_195f3c0b0b948236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_195F3C0B0B948236.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_195f3c0b0b948236(regime);
                    bencher.iter(|| reference_195f3c0b0b948236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_262A1754C88B8D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_262a1754c88b8d36(regime);
                    bencher.iter(|| native_262a1754c88b8d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_262A1754C88B8D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_262a1754c88b8d36(regime);
                    bencher.iter(|| rust_262a1754c88b8d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_262A1754C88B8D36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_262a1754c88b8d36(regime);
                    bencher.iter(|| reference_262a1754c88b8d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AF8D6CDA10BF99B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9af8d6cda10bf99b(regime);
                    bencher.iter(|| native_9af8d6cda10bf99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AF8D6CDA10BF99B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9af8d6cda10bf99b(regime);
                    bencher.iter(|| rust_9af8d6cda10bf99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AF8D6CDA10BF99B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9af8d6cda10bf99b(regime);
                    bencher.iter(|| reference_9af8d6cda10bf99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C7CBCE8039F022C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c7cbce8039f022c(regime);
                    bencher.iter(|| native_5c7cbce8039f022c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C7CBCE8039F022C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c7cbce8039f022c(regime);
                    bencher.iter(|| rust_5c7cbce8039f022c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C7CBCE8039F022C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c7cbce8039f022c(regime);
                    bencher.iter(|| reference_5c7cbce8039f022c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_302AA894D29EDB9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_302aa894d29edb9a(regime);
                    bencher.iter(|| native_302aa894d29edb9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_302AA894D29EDB9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_302aa894d29edb9a(regime);
                    bencher.iter(|| rust_302aa894d29edb9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_302AA894D29EDB9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_302aa894d29edb9a(regime);
                    bencher.iter(|| reference_302aa894d29edb9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CFB8D4B2F2CCF95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3cfb8d4b2f2ccf95(regime);
                    bencher.iter(|| native_3cfb8d4b2f2ccf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CFB8D4B2F2CCF95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cfb8d4b2f2ccf95(regime);
                    bencher.iter(|| rust_3cfb8d4b2f2ccf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CFB8D4B2F2CCF95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cfb8d4b2f2ccf95(regime);
                    bencher.iter(|| reference_3cfb8d4b2f2ccf95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7601001724ED8F94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7601001724ed8f94(regime);
                    bencher.iter(|| rust_7601001724ed8f94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7601001724ED8F94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7601001724ed8f94(regime);
                    bencher.iter(|| reference_7601001724ed8f94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48C549E059EFE141.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48c549e059efe141(regime);
                    bencher.iter(|| native_48c549e059efe141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48C549E059EFE141.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48c549e059efe141(regime);
                    bencher.iter(|| rust_48c549e059efe141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48C549E059EFE141.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48c549e059efe141(regime);
                    bencher.iter(|| reference_48c549e059efe141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_668D3B8BD9B01C46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_668d3b8bd9b01c46(regime);
                    bencher.iter(|| native_668d3b8bd9b01c46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_668D3B8BD9B01C46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_668d3b8bd9b01c46(regime);
                    bencher.iter(|| rust_668d3b8bd9b01c46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_668D3B8BD9B01C46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_668d3b8bd9b01c46(regime);
                    bencher.iter(|| reference_668d3b8bd9b01c46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60718315416221A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60718315416221a3(regime);
                    bencher.iter(|| native_60718315416221a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60718315416221A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60718315416221a3(regime);
                    bencher.iter(|| rust_60718315416221a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60718315416221A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60718315416221a3(regime);
                    bencher.iter(|| reference_60718315416221a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4ED5CB5A2CB3E207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ed5cb5a2cb3e207(regime);
                    bencher.iter(|| native_4ed5cb5a2cb3e207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4ED5CB5A2CB3E207.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ed5cb5a2cb3e207(regime);
                    bencher.iter(|| rust_4ed5cb5a2cb3e207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4ED5CB5A2CB3E207.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ed5cb5a2cb3e207(regime);
                    bencher.iter(|| reference_4ed5cb5a2cb3e207(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F4B632C30B4198B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f4b632c30b4198b(regime);
                    bencher.iter(|| native_6f4b632c30b4198b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F4B632C30B4198B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f4b632c30b4198b(regime);
                    bencher.iter(|| rust_6f4b632c30b4198b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F4B632C30B4198B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f4b632c30b4198b(regime);
                    bencher.iter(|| reference_6f4b632c30b4198b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40B31672FB85AF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40b31672fb85af57(regime);
                    bencher.iter(|| rust_40b31672fb85af57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40B31672FB85AF57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40b31672fb85af57(regime);
                    bencher.iter(|| reference_40b31672fb85af57(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_789E3B4A980645F7 , REFERENCE_789E3B4A980645F7 , RUST_CA2ACF9E343A28CC , REFERENCE_CA2ACF9E343A28CC , NATIVE_9821202995DEDA7D , RUST_9821202995DEDA7D , REFERENCE_9821202995DEDA7D , RUST_91F1776AC6B2DCB9 , REFERENCE_91F1776AC6B2DCB9 , NATIVE_B926EC683CCFE85D , RUST_B926EC683CCFE85D , REFERENCE_B926EC683CCFE85D , NATIVE_6DEA50B6AEFFD4E5 , RUST_6DEA50B6AEFFD4E5 , REFERENCE_6DEA50B6AEFFD4E5 , NATIVE_D81F0B2D4096DE93 , RUST_D81F0B2D4096DE93 , REFERENCE_D81F0B2D4096DE93 , NATIVE_195F3C0B0B948236 , RUST_195F3C0B0B948236 , REFERENCE_195F3C0B0B948236 , NATIVE_262A1754C88B8D36 , RUST_262A1754C88B8D36 , REFERENCE_262A1754C88B8D36 , NATIVE_9AF8D6CDA10BF99B , RUST_9AF8D6CDA10BF99B , REFERENCE_9AF8D6CDA10BF99B , NATIVE_5C7CBCE8039F022C , RUST_5C7CBCE8039F022C , REFERENCE_5C7CBCE8039F022C , NATIVE_302AA894D29EDB9A , RUST_302AA894D29EDB9A , REFERENCE_302AA894D29EDB9A , NATIVE_3CFB8D4B2F2CCF95 , RUST_3CFB8D4B2F2CCF95 , REFERENCE_3CFB8D4B2F2CCF95 , RUST_7601001724ED8F94 , REFERENCE_7601001724ED8F94 , NATIVE_48C549E059EFE141 , RUST_48C549E059EFE141 , REFERENCE_48C549E059EFE141 , NATIVE_668D3B8BD9B01C46 , RUST_668D3B8BD9B01C46 , REFERENCE_668D3B8BD9B01C46 , NATIVE_60718315416221A3 , RUST_60718315416221A3 , REFERENCE_60718315416221A3 , NATIVE_4ED5CB5A2CB3E207 , RUST_4ED5CB5A2CB3E207 , REFERENCE_4ED5CB5A2CB3E207 , NATIVE_6F4B632C30B4198B , RUST_6F4B632C30B4198B , REFERENCE_6F4B632C30B4198B , RUST_40B31672FB85AF57 , REFERENCE_40B31672FB85AF57] , } , } ,);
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
