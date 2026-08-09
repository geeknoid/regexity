//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_unicode_000";
regexity::regex!(Native0, "([\\n\\r'\\u2028\\u2029])", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([\\n\\r'\\u2028\\u2029])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\S\\s", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\S\\s", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\d\\d\\:\\d\\d\\:\\d\\d", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\d\\d\\:\\d\\d\\:\\d\\d", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^ |@]>", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^ |@]>", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^\\\\]\\/", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^\\\\]\\/", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\s#", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s#", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[\\s,{]_Fragment[\\s,}]", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\s,{]_Fragment[\\s,}]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[^:/?#]:\\/\\/[^?#]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[^:/?#]:\\/\\/[^?#]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[\\s,{]__astro_tag_component__[\\s,}]",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "[\\s,{]__astro_tag_component__[\\s,}]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\\\(\\W)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\\\(\\W)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\\\([^\\da-f])", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\\\([^\\da-f])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "-(\\w)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "-(\\w)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\n([^\\n])", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\n([^\\n])", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\\\(.)", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\\\(.)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "-([a-z\\d])", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "-([a-z\\d])", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\\\[\\s\\S]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\\\[\\s\\S]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "-.", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "-.", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\\\\\D", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\\\\\D", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "vec\\d", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "vec\\d", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\\\[^\"]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\\\[^\"]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\/\\.\\w", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\/\\.\\w", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "mat\\d", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "mat\\d", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "-\\w", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "-\\w", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "<!--\\[if\\s", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "<!--\\[if\\s", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, ",pattern.case_insensitive", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, ",pattern.case_insensitive", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ",regexoptions.ignorecase", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ",regexoptions.ignorecase", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[\\w).+\\-_$\\]]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[\\w).+\\-_$\\]]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^\\[\\]\\w$.]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^\\[\\]\\w$.]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "[\\p{Nonspacing_Mark}\\p{Enclosing_Mark}]",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "[\\p{Nonspacing_Mark}\\p{Enclosing_Mark}]",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\S", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\S", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\W", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\W", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\D", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\D", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2418usize,
        id: "77969fdd6031b2b4",
        pattern: "([\\n\\r'\\u2028\\u2029])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/escapeId.ts",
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
        index: 7302usize,
        id: "5013033cc345180d",
        pattern: "\\S\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 8045usize,
        id: "26cbf23f29b2a025",
        pattern: "\\d\\d\\:\\d\\d\\:\\d\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Config.js",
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
        index: 5856usize,
        id: "82f882730cc05013",
        pattern: "[^ |@]>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/parse-overrides/src/index.ts",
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
        index: 5979usize,
        id: "ac2e2697c1be589e",
        pattern: "[^\\\\]\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/cli.js",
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
        index: 8149usize,
        id: "b1eeff1a090ce1e1",
        pattern: "\\s#",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 5730usize,
        id: "73a797cbb42537dc",
        pattern: "[\\s,{]_Fragment[\\s,}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/vite-plugin-mdx-postprocess.ts",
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
        index: 5920usize,
        id: "740d31c87fa5c914",
        pattern: "[^:/?#]:\\/\\/[^?#]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/max-len.js",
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
        index: 5731usize,
        id: "9ba2b980de069a9d",
        pattern: "[\\s,{]__astro_tag_component__[\\s,}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/vite-plugin-mdx-postprocess.ts",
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
        index: 7494usize,
        id: "293b0b36afd68ac1",
        pattern: "\\\\(\\W)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 7489usize,
        id: "48789bb148a3c374",
        pattern: "\\\\([^\\da-f])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/massage-ast/index.js",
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
        index: 3304usize,
        id: "7cc559d22f1e1560",
        pattern: "-(\\w)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/identifierHelpers.ts",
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
        index: 8064usize,
        id: "a8738acf9b131964",
        pattern: "\\n([^\\n])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/MultiStats.js",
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
        index: 7466usize,
        id: "bdc486389f19ad36",
        pattern: "\\\\(.)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/2-analyze/css/css-prune.js",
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
        index: 3299usize,
        id: "d38e652659e7b37d",
        pattern: "-([a-z\\d])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-css-to-react.ts",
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
        index: 7517usize,
        id: "06501b452af06ed5",
        pattern: "\\\\[\\s\\S]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/common/PSelectorParser.ts",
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
        index: 3344usize,
        id: "07d01807b497e742",
        pattern: "-.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/bin/lib/options.js",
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
        index: 7529usize,
        id: "49a4c93cc042b5ed",
        pattern: "\\\\\\D",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-useless-escape.js",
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
        index: 13885usize,
        id: "64c1d5b6e6e335ed",
        pattern: "vec\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 7519usize,
        id: "71b4bee48db9c9b5",
        pattern: "\\\\[^\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/printer-yaml.js",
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
        index: 6864usize,
        id: "87b30ed860f011cf",
        pattern: "\\/\\.\\w",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/sirv.ts",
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
        index: 13542usize,
        id: "c2f0e1a4fd9c7455",
        pattern: "mat\\d",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 3386usize,
        id: "deb01a17de471e01",
        pattern: "-\\w",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/general.ts",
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
        index: 4215usize,
        id: "e2c99fc4f22619b3",
        pattern: "<!--\\[if\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/htmlMinify.js",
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
        index: 3284usize,
        id: "46544af59736a841",
        pattern: ",pattern.case_insensitive",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 3286usize,
        id: "8c9d943e95085f6c",
        pattern: ",regexoptions.ignorecase",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 5790usize,
        id: "004337ac73fc0749",
        pattern: "[\\w).+\\-_$\\]]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/compat/transformFilter.ts",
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
        index: 5973usize,
        id: "02bd0a44cf2209a4",
        pattern: "[^\\[\\]\\w$.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/expressjs/express/blob/023767fe9872e029271df1418f73401bff20ff40/lib/response.js",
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
        index: 5705usize,
        id: "05ec9028411592dd",
        pattern: "[\\p{Nonspacing_Mark}\\p{Enclosing_Mark}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/get-string-width.js",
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
        index: 7294usize,
        id: "09502d07b5de45d8",
        pattern: "\\S",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-tabs.js",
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
        index: 7304usize,
        id: "09503107b5de4ca4",
        pattern: "\\W",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-haste-map/src/index.ts",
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
        index: 7277usize,
        id: "09504407b5de6ced",
        pattern: "\\D",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/core.js",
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
    fn setup_rust_77969fdd6031b2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77969FDD6031B2B4,
        GROUP_NAME,
        "count_rust_n_r_u2028_u2029_77969fdd6031b2b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77969fdd6031b2b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77969fdd6031b2b4)]
    fn rust_77969fdd6031b2b4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77969fdd6031b2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77969fdd6031b2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77969FDD6031B2B4,
        GROUP_NAME,
        "count_rust_n_r_u2028_u2029_77969fdd6031b2b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77969fdd6031b2b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77969fdd6031b2b4)]
    fn reference_77969fdd6031b2b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77969fdd6031b2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5013033cc345180d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5013033CC345180D,
        GROUP_NAME,
        "count_javascript_s_s_5013033cc345180d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5013033cc345180d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5013033cc345180d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5013033cc345180d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5013033cc345180d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5013033cc345180d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5013033cc345180d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5013033cc345180d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5013033cc345180d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5013033cc345180d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5013033cc345180d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5013033cc345180d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5013033cc345180d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5013033cc345180d)]
    fn native_5013033cc345180d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5013033cc345180d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5013033cc345180d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5013033CC345180D, GROUP_NAME, "count_rust_s_s_5013033cc345180d")]
    #[bench::empty(args = (0usize), setup = setup_rust_5013033cc345180d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5013033cc345180d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5013033cc345180d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5013033cc345180d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5013033cc345180d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5013033cc345180d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5013033cc345180d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5013033cc345180d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5013033cc345180d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5013033cc345180d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5013033cc345180d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5013033cc345180d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5013033cc345180d)]
    fn rust_5013033cc345180d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5013033cc345180d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5013033cc345180d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5013033CC345180D,
        GROUP_NAME,
        "count_rust_s_s_5013033cc345180d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5013033cc345180d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5013033cc345180d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5013033cc345180d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5013033cc345180d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5013033cc345180d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5013033cc345180d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5013033cc345180d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5013033cc345180d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5013033cc345180d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5013033cc345180d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5013033cc345180d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5013033cc345180d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5013033cc345180d)]
    fn reference_5013033cc345180d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5013033cc345180d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26cbf23f29b2a025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26CBF23F29B2A025,
        GROUP_NAME,
        "count_javascript_d_d_d_d_26cbf23f29b2a025"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::space_run(args = (8usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::alternating(args = (10usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26cbf23f29b2a025)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26cbf23f29b2a025)]
    fn native_26cbf23f29b2a025(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26cbf23f29b2a025"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26cbf23f29b2a025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26CBF23F29B2A025,
        GROUP_NAME,
        "count_rust_d_d_d_d_26cbf23f29b2a025"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26cbf23f29b2a025)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26cbf23f29b2a025)]
    fn rust_26cbf23f29b2a025(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26cbf23f29b2a025"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26cbf23f29b2a025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26CBF23F29B2A025,
        GROUP_NAME,
        "count_rust_d_d_d_d_26cbf23f29b2a025"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26cbf23f29b2a025)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26cbf23f29b2a025)]
    fn reference_26cbf23f29b2a025(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26cbf23f29b2a025"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82f882730cc05013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82F882730CC05013,
        GROUP_NAME,
        "count_rust_pattern_82f882730cc05013"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82f882730cc05013)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82f882730cc05013)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82f882730cc05013)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82f882730cc05013)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82f882730cc05013)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82f882730cc05013)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82f882730cc05013)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82f882730cc05013)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82f882730cc05013)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82f882730cc05013)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82f882730cc05013)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82f882730cc05013)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82f882730cc05013)]
    fn rust_82f882730cc05013(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82f882730cc05013"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82f882730cc05013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82F882730CC05013,
        GROUP_NAME,
        "count_rust_pattern_82f882730cc05013"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82f882730cc05013)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82f882730cc05013)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82f882730cc05013)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82f882730cc05013)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82f882730cc05013)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82f882730cc05013)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82f882730cc05013)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82f882730cc05013)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82f882730cc05013)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82f882730cc05013)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82f882730cc05013)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82f882730cc05013)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82f882730cc05013)]
    fn reference_82f882730cc05013(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82f882730cc05013"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac2e2697c1be589e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC2E2697C1BE589E,
        GROUP_NAME,
        "count_rust_pattern_ac2e2697c1be589e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac2e2697c1be589e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac2e2697c1be589e)]
    fn rust_ac2e2697c1be589e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac2e2697c1be589e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac2e2697c1be589e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC2E2697C1BE589E,
        GROUP_NAME,
        "count_rust_pattern_ac2e2697c1be589e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac2e2697c1be589e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac2e2697c1be589e)]
    fn reference_ac2e2697c1be589e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac2e2697c1be589e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1eeff1a090ce1e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1EEFF1A090CE1E1,
        GROUP_NAME,
        "count_javascript_s_b1eeff1a090ce1e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1eeff1a090ce1e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1eeff1a090ce1e1)]
    fn native_b1eeff1a090ce1e1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1eeff1a090ce1e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1eeff1a090ce1e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1EEFF1A090CE1E1, GROUP_NAME, "count_rust_s_b1eeff1a090ce1e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1eeff1a090ce1e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1eeff1a090ce1e1)]
    fn rust_b1eeff1a090ce1e1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1eeff1a090ce1e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1eeff1a090ce1e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1EEFF1A090CE1E1,
        GROUP_NAME,
        "count_rust_s_b1eeff1a090ce1e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1eeff1a090ce1e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1eeff1a090ce1e1)]
    fn reference_b1eeff1a090ce1e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1eeff1a090ce1e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73a797cbb42537dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73A797CBB42537DC,
        GROUP_NAME,
        "count_javascript_s_fragment_s_73a797cbb42537dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73a797cbb42537dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73a797cbb42537dc)]
    fn native_73a797cbb42537dc(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73a797cbb42537dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73a797cbb42537dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73A797CBB42537DC,
        GROUP_NAME,
        "count_rust_s_fragment_s_73a797cbb42537dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73a797cbb42537dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73a797cbb42537dc)]
    fn rust_73a797cbb42537dc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73a797cbb42537dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73a797cbb42537dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73A797CBB42537DC,
        GROUP_NAME,
        "count_rust_s_fragment_s_73a797cbb42537dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73a797cbb42537dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73a797cbb42537dc)]
    fn reference_73a797cbb42537dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73a797cbb42537dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_740d31c87fa5c914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_740D31C87FA5C914,
        GROUP_NAME,
        "count_rust_pattern_740d31c87fa5c914"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_740d31c87fa5c914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_740d31c87fa5c914)]
    fn rust_740d31c87fa5c914(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_740d31c87fa5c914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_740d31c87fa5c914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_740D31C87FA5C914,
        GROUP_NAME,
        "count_rust_pattern_740d31c87fa5c914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_740d31c87fa5c914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_740d31c87fa5c914)]
    fn reference_740d31c87fa5c914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_740d31c87fa5c914"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ba2b980de069a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BA2B980DE069A9D,
        GROUP_NAME,
        "count_javascript_s_astro_tag_component_9ba2b980de069a9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ba2b980de069a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ba2b980de069a9d)]
    fn native_9ba2b980de069a9d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ba2b980de069a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ba2b980de069a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BA2B980DE069A9D,
        GROUP_NAME,
        "count_rust_s_astro_tag_component_9ba2b980de069a9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ba2b980de069a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ba2b980de069a9d)]
    fn rust_9ba2b980de069a9d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ba2b980de069a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ba2b980de069a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BA2B980DE069A9D,
        GROUP_NAME,
        "count_rust_s_astro_tag_component_9ba2b980de069a9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ba2b980de069a9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ba2b980de069a9d)]
    fn reference_9ba2b980de069a9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ba2b980de069a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_293b0b36afd68ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_293B0B36AFD68AC1,
        GROUP_NAME,
        "count_javascript_w_293b0b36afd68ac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::space_run(args = (8usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::alternating(args = (10usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_293b0b36afd68ac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_293b0b36afd68ac1)]
    fn native_293b0b36afd68ac1(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_293b0b36afd68ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_293b0b36afd68ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_293B0B36AFD68AC1, GROUP_NAME, "count_rust_w_293b0b36afd68ac1")]
    #[bench::empty(args = (0usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_293b0b36afd68ac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_293b0b36afd68ac1)]
    fn rust_293b0b36afd68ac1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_293b0b36afd68ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_293b0b36afd68ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_293B0B36AFD68AC1,
        GROUP_NAME,
        "count_rust_w_293b0b36afd68ac1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_293b0b36afd68ac1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_293b0b36afd68ac1)]
    fn reference_293b0b36afd68ac1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_293b0b36afd68ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48789bb148a3c374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48789BB148A3C374,
        GROUP_NAME,
        "count_javascript_da_f_48789bb148a3c374"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48789bb148a3c374)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48789bb148a3c374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48789bb148a3c374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48789bb148a3c374)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48789bb148a3c374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48789bb148a3c374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48789bb148a3c374)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48789bb148a3c374)]
    #[bench::space_run(args = (8usize), setup = setup_native_48789bb148a3c374)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48789bb148a3c374)]
    #[bench::alternating(args = (10usize), setup = setup_native_48789bb148a3c374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48789bb148a3c374)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48789bb148a3c374)]
    fn native_48789bb148a3c374(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48789bb148a3c374"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48789bb148a3c374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_48789BB148A3C374, GROUP_NAME, "count_rust_da_f_48789bb148a3c374")]
    #[bench::empty(args = (0usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48789bb148a3c374)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48789bb148a3c374)]
    fn rust_48789bb148a3c374(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48789bb148a3c374"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48789bb148a3c374(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48789BB148A3C374,
        GROUP_NAME,
        "count_rust_da_f_48789bb148a3c374"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48789bb148a3c374)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48789bb148a3c374)]
    fn reference_48789bb148a3c374(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48789bb148a3c374"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7cc559d22f1e1560(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7CC559D22F1E1560,
        GROUP_NAME,
        "count_javascript_w_7cc559d22f1e1560"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::space_run(args = (8usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::alternating(args = (10usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7cc559d22f1e1560)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7cc559d22f1e1560)]
    fn native_7cc559d22f1e1560(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7cc559d22f1e1560"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cc559d22f1e1560(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7CC559D22F1E1560, GROUP_NAME, "count_rust_w_7cc559d22f1e1560")]
    #[bench::empty(args = (0usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cc559d22f1e1560)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cc559d22f1e1560)]
    fn rust_7cc559d22f1e1560(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cc559d22f1e1560"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cc559d22f1e1560(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CC559D22F1E1560,
        GROUP_NAME,
        "count_rust_w_7cc559d22f1e1560"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cc559d22f1e1560)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cc559d22f1e1560)]
    fn reference_7cc559d22f1e1560(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cc559d22f1e1560"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8738acf9b131964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A8738ACF9B131964, GROUP_NAME, "count_rust_n_n_a8738acf9b131964")]
    #[bench::empty(args = (0usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8738acf9b131964)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8738acf9b131964)]
    fn rust_a8738acf9b131964(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8738acf9b131964"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8738acf9b131964(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8738ACF9B131964,
        GROUP_NAME,
        "count_rust_n_n_a8738acf9b131964"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8738acf9b131964)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8738acf9b131964)]
    fn reference_a8738acf9b131964(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8738acf9b131964"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdc486389f19ad36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDC486389F19AD36,
        GROUP_NAME,
        "count_javascript_pattern_bdc486389f19ad36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdc486389f19ad36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdc486389f19ad36)]
    fn native_bdc486389f19ad36(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdc486389f19ad36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc486389f19ad36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC486389F19AD36,
        GROUP_NAME,
        "count_rust_pattern_bdc486389f19ad36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc486389f19ad36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc486389f19ad36)]
    fn rust_bdc486389f19ad36(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc486389f19ad36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc486389f19ad36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC486389F19AD36,
        GROUP_NAME,
        "count_rust_pattern_bdc486389f19ad36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc486389f19ad36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc486389f19ad36)]
    fn reference_bdc486389f19ad36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc486389f19ad36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d38e652659e7b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D38E652659E7B37D,
        GROUP_NAME,
        "count_javascript_a_z_d_d38e652659e7b37d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d38e652659e7b37d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d38e652659e7b37d)]
    fn native_d38e652659e7b37d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d38e652659e7b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d38e652659e7b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D38E652659E7B37D, GROUP_NAME, "count_rust_a_z_d_d38e652659e7b37d")]
    #[bench::empty(args = (0usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d38e652659e7b37d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d38e652659e7b37d)]
    fn rust_d38e652659e7b37d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d38e652659e7b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d38e652659e7b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D38E652659E7B37D,
        GROUP_NAME,
        "count_rust_a_z_d_d38e652659e7b37d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d38e652659e7b37d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d38e652659e7b37d)]
    fn reference_d38e652659e7b37d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d38e652659e7b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06501b452af06ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06501B452AF06ED5,
        GROUP_NAME,
        "count_javascript_s_s_06501b452af06ed5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06501b452af06ed5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06501b452af06ed5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06501b452af06ed5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06501b452af06ed5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06501b452af06ed5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06501b452af06ed5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06501b452af06ed5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06501b452af06ed5)]
    #[bench::space_run(args = (8usize), setup = setup_native_06501b452af06ed5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06501b452af06ed5)]
    #[bench::alternating(args = (10usize), setup = setup_native_06501b452af06ed5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06501b452af06ed5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06501b452af06ed5)]
    fn native_06501b452af06ed5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06501b452af06ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06501b452af06ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06501B452AF06ED5, GROUP_NAME, "count_rust_s_s_06501b452af06ed5")]
    #[bench::empty(args = (0usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06501b452af06ed5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06501b452af06ed5)]
    fn rust_06501b452af06ed5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06501b452af06ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06501b452af06ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06501B452AF06ED5,
        GROUP_NAME,
        "count_rust_s_s_06501b452af06ed5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06501b452af06ed5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06501b452af06ed5)]
    fn reference_06501b452af06ed5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06501b452af06ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07d01807b497e742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07D01807B497E742,
        GROUP_NAME,
        "count_javascript_pattern_07d01807b497e742"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07d01807b497e742)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07d01807b497e742)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07d01807b497e742)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07d01807b497e742)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07d01807b497e742)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07d01807b497e742)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07d01807b497e742)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07d01807b497e742)]
    #[bench::space_run(args = (8usize), setup = setup_native_07d01807b497e742)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07d01807b497e742)]
    #[bench::alternating(args = (10usize), setup = setup_native_07d01807b497e742)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07d01807b497e742)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07d01807b497e742)]
    fn native_07d01807b497e742(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07d01807b497e742"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07d01807b497e742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07D01807B497E742,
        GROUP_NAME,
        "count_rust_pattern_07d01807b497e742"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07d01807b497e742)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07d01807b497e742)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07d01807b497e742)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07d01807b497e742)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07d01807b497e742)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07d01807b497e742)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07d01807b497e742)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07d01807b497e742)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07d01807b497e742)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07d01807b497e742)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07d01807b497e742)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07d01807b497e742)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07d01807b497e742)]
    fn rust_07d01807b497e742(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07d01807b497e742"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07d01807b497e742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07D01807B497E742,
        GROUP_NAME,
        "count_rust_pattern_07d01807b497e742"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07d01807b497e742)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07d01807b497e742)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07d01807b497e742)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07d01807b497e742)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07d01807b497e742)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07d01807b497e742)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07d01807b497e742)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07d01807b497e742)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07d01807b497e742)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07d01807b497e742)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07d01807b497e742)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07d01807b497e742)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07d01807b497e742)]
    fn reference_07d01807b497e742(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07d01807b497e742"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49a4c93cc042b5ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49A4C93CC042B5ED,
        GROUP_NAME,
        "count_javascript_d_49a4c93cc042b5ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49a4c93cc042b5ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49a4c93cc042b5ed)]
    fn native_49a4c93cc042b5ed(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49a4c93cc042b5ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49a4c93cc042b5ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_49A4C93CC042B5ED, GROUP_NAME, "count_rust_d_49a4c93cc042b5ed")]
    #[bench::empty(args = (0usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49a4c93cc042b5ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49a4c93cc042b5ed)]
    fn rust_49a4c93cc042b5ed(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49a4c93cc042b5ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49a4c93cc042b5ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49A4C93CC042B5ED,
        GROUP_NAME,
        "count_rust_d_49a4c93cc042b5ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49a4c93cc042b5ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49a4c93cc042b5ed)]
    fn reference_49a4c93cc042b5ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49a4c93cc042b5ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64c1d5b6e6e335ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64C1D5B6E6E335ED,
        GROUP_NAME,
        "count_javascript_vec_d_64c1d5b6e6e335ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64c1d5b6e6e335ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64c1d5b6e6e335ed)]
    fn native_64c1d5b6e6e335ed(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64c1d5b6e6e335ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64c1d5b6e6e335ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_64C1D5B6E6E335ED, GROUP_NAME, "count_rust_vec_d_64c1d5b6e6e335ed")]
    #[bench::empty(args = (0usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64c1d5b6e6e335ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64c1d5b6e6e335ed)]
    fn rust_64c1d5b6e6e335ed(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64c1d5b6e6e335ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64c1d5b6e6e335ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64C1D5B6E6E335ED,
        GROUP_NAME,
        "count_rust_vec_d_64c1d5b6e6e335ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64c1d5b6e6e335ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64c1d5b6e6e335ed)]
    fn reference_64c1d5b6e6e335ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64c1d5b6e6e335ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71b4bee48db9c9b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71B4BEE48DB9C9B5,
        GROUP_NAME,
        "count_rust_pattern_71b4bee48db9c9b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71b4bee48db9c9b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71b4bee48db9c9b5)]
    fn rust_71b4bee48db9c9b5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71b4bee48db9c9b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71b4bee48db9c9b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71B4BEE48DB9C9B5,
        GROUP_NAME,
        "count_rust_pattern_71b4bee48db9c9b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71b4bee48db9c9b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71b4bee48db9c9b5)]
    fn reference_71b4bee48db9c9b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71b4bee48db9c9b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87b30ed860f011cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87B30ED860F011CF,
        GROUP_NAME,
        "count_javascript_w_87b30ed860f011cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87b30ed860f011cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87b30ed860f011cf)]
    fn native_87b30ed860f011cf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87b30ed860f011cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87b30ed860f011cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_87B30ED860F011CF, GROUP_NAME, "count_rust_w_87b30ed860f011cf")]
    #[bench::empty(args = (0usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87b30ed860f011cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87b30ed860f011cf)]
    fn rust_87b30ed860f011cf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87b30ed860f011cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87b30ed860f011cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87B30ED860F011CF,
        GROUP_NAME,
        "count_rust_w_87b30ed860f011cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87b30ed860f011cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87b30ed860f011cf)]
    fn reference_87b30ed860f011cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87b30ed860f011cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2f0e1a4fd9c7455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2F0E1A4FD9C7455,
        GROUP_NAME,
        "count_javascript_mat_d_c2f0e1a4fd9c7455"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2f0e1a4fd9c7455)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2f0e1a4fd9c7455)]
    fn native_c2f0e1a4fd9c7455(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2f0e1a4fd9c7455"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2f0e1a4fd9c7455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C2F0E1A4FD9C7455, GROUP_NAME, "count_rust_mat_d_c2f0e1a4fd9c7455")]
    #[bench::empty(args = (0usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2f0e1a4fd9c7455)]
    fn rust_c2f0e1a4fd9c7455(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2f0e1a4fd9c7455"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2f0e1a4fd9c7455(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2F0E1A4FD9C7455,
        GROUP_NAME,
        "count_rust_mat_d_c2f0e1a4fd9c7455"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2f0e1a4fd9c7455)]
    fn reference_c2f0e1a4fd9c7455(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2f0e1a4fd9c7455"
        );
        std::hint::black_box(result)
    }
    fn setup_native_deb01a17de471e01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEB01A17DE471E01,
        GROUP_NAME,
        "count_javascript_w_deb01a17de471e01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_deb01a17de471e01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_deb01a17de471e01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_deb01a17de471e01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_deb01a17de471e01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_deb01a17de471e01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_deb01a17de471e01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_deb01a17de471e01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_deb01a17de471e01)]
    #[bench::space_run(args = (8usize), setup = setup_native_deb01a17de471e01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_deb01a17de471e01)]
    #[bench::alternating(args = (10usize), setup = setup_native_deb01a17de471e01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_deb01a17de471e01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_deb01a17de471e01)]
    fn native_deb01a17de471e01(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_deb01a17de471e01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_deb01a17de471e01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DEB01A17DE471E01, GROUP_NAME, "count_rust_w_deb01a17de471e01")]
    #[bench::empty(args = (0usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_deb01a17de471e01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_deb01a17de471e01)]
    fn rust_deb01a17de471e01(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_deb01a17de471e01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_deb01a17de471e01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEB01A17DE471E01,
        GROUP_NAME,
        "count_rust_w_deb01a17de471e01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_deb01a17de471e01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_deb01a17de471e01)]
    fn reference_deb01a17de471e01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_deb01a17de471e01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2c99fc4f22619b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2C99FC4F22619B3,
        GROUP_NAME,
        "count_javascript_if_s_e2c99fc4f22619b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2c99fc4f22619b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2c99fc4f22619b3)]
    fn native_e2c99fc4f22619b3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2c99fc4f22619b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2c99fc4f22619b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2C99FC4F22619B3, GROUP_NAME, "count_rust_if_s_e2c99fc4f22619b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2c99fc4f22619b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2c99fc4f22619b3)]
    fn rust_e2c99fc4f22619b3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2c99fc4f22619b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2c99fc4f22619b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2C99FC4F22619B3,
        GROUP_NAME,
        "count_rust_if_s_e2c99fc4f22619b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2c99fc4f22619b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2c99fc4f22619b3)]
    fn reference_e2c99fc4f22619b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2c99fc4f22619b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46544af59736a841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46544AF59736A841,
        GROUP_NAME,
        "count_javascript_pattern_case_insensitive_46544af59736a841"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46544af59736a841)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46544af59736a841)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46544af59736a841)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46544af59736a841)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46544af59736a841)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46544af59736a841)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46544af59736a841)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46544af59736a841)]
    #[bench::space_run(args = (8usize), setup = setup_native_46544af59736a841)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46544af59736a841)]
    #[bench::alternating(args = (10usize), setup = setup_native_46544af59736a841)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46544af59736a841)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46544af59736a841)]
    fn native_46544af59736a841(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46544af59736a841"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46544af59736a841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46544AF59736A841,
        GROUP_NAME,
        "count_rust_pattern_case_insensitive_46544af59736a841"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46544af59736a841)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46544af59736a841)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46544af59736a841)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46544af59736a841)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46544af59736a841)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46544af59736a841)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46544af59736a841)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46544af59736a841)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46544af59736a841)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46544af59736a841)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46544af59736a841)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46544af59736a841)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46544af59736a841)]
    fn rust_46544af59736a841(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46544af59736a841"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46544af59736a841(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46544AF59736A841,
        GROUP_NAME,
        "count_rust_pattern_case_insensitive_46544af59736a841"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46544af59736a841)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46544af59736a841)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46544af59736a841)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46544af59736a841)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46544af59736a841)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46544af59736a841)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46544af59736a841)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46544af59736a841)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46544af59736a841)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46544af59736a841)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46544af59736a841)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46544af59736a841)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46544af59736a841)]
    fn reference_46544af59736a841(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46544af59736a841"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c9d943e95085f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C9D943E95085F6C,
        GROUP_NAME,
        "count_javascript_regexoptions_ignorecase_8c9d943e95085f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c9d943e95085f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c9d943e95085f6c)]
    fn native_8c9d943e95085f6c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c9d943e95085f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c9d943e95085f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C9D943E95085F6C,
        GROUP_NAME,
        "count_rust_regexoptions_ignorecase_8c9d943e95085f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c9d943e95085f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c9d943e95085f6c)]
    fn rust_8c9d943e95085f6c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c9d943e95085f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c9d943e95085f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C9D943E95085F6C,
        GROUP_NAME,
        "count_rust_regexoptions_ignorecase_8c9d943e95085f6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c9d943e95085f6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c9d943e95085f6c)]
    fn reference_8c9d943e95085f6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c9d943e95085f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_004337ac73fc0749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_004337AC73FC0749,
        GROUP_NAME,
        "count_javascript_w_004337ac73fc0749"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_004337ac73fc0749)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_004337ac73fc0749)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_004337ac73fc0749)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_004337ac73fc0749)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_004337ac73fc0749)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_004337ac73fc0749)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_004337ac73fc0749)]
    #[bench::zero_run(args = (7usize), setup = setup_native_004337ac73fc0749)]
    #[bench::space_run(args = (8usize), setup = setup_native_004337ac73fc0749)]
    #[bench::newline_run(args = (9usize), setup = setup_native_004337ac73fc0749)]
    #[bench::alternating(args = (10usize), setup = setup_native_004337ac73fc0749)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_004337ac73fc0749)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_004337ac73fc0749)]
    fn native_004337ac73fc0749(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_004337ac73fc0749"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_004337ac73fc0749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_004337AC73FC0749, GROUP_NAME, "count_rust_w_004337ac73fc0749")]
    #[bench::empty(args = (0usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::space_run(args = (8usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::alternating(args = (10usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_004337ac73fc0749)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_004337ac73fc0749)]
    fn rust_004337ac73fc0749(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_004337ac73fc0749"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_004337ac73fc0749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_004337AC73FC0749,
        GROUP_NAME,
        "count_rust_w_004337ac73fc0749"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_004337ac73fc0749)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_004337ac73fc0749)]
    fn reference_004337ac73fc0749(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_004337ac73fc0749"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02bd0a44cf2209a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02BD0A44CF2209A4,
        GROUP_NAME,
        "count_javascript_w_02bd0a44cf2209a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02bd0a44cf2209a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02bd0a44cf2209a4)]
    fn native_02bd0a44cf2209a4(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02bd0a44cf2209a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02bd0a44cf2209a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_02BD0A44CF2209A4, GROUP_NAME, "count_rust_w_02bd0a44cf2209a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02bd0a44cf2209a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02bd0a44cf2209a4)]
    fn rust_02bd0a44cf2209a4(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02bd0a44cf2209a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02bd0a44cf2209a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02BD0A44CF2209A4,
        GROUP_NAME,
        "count_rust_w_02bd0a44cf2209a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02bd0a44cf2209a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02bd0a44cf2209a4)]
    fn reference_02bd0a44cf2209a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02bd0a44cf2209a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05ec9028411592dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05EC9028411592DD,
        GROUP_NAME,
        "count_rust_p_nonspacing_mark_p_05ec9028411592dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05ec9028411592dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05ec9028411592dd)]
    fn rust_05ec9028411592dd(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05ec9028411592dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05ec9028411592dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05EC9028411592DD,
        GROUP_NAME,
        "count_rust_p_nonspacing_mark_p_05ec9028411592dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05ec9028411592dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05ec9028411592dd)]
    fn reference_05ec9028411592dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05ec9028411592dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09502d07b5de45d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09502D07B5DE45D8,
        GROUP_NAME,
        "count_javascript_s_09502d07b5de45d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09502d07b5de45d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09502d07b5de45d8)]
    fn native_09502d07b5de45d8(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09502d07b5de45d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09502d07b5de45d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09502D07B5DE45D8, GROUP_NAME, "count_rust_s_09502d07b5de45d8")]
    #[bench::empty(args = (0usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09502d07b5de45d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09502d07b5de45d8)]
    fn rust_09502d07b5de45d8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09502d07b5de45d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09502d07b5de45d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09502D07B5DE45D8,
        GROUP_NAME,
        "count_rust_s_09502d07b5de45d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09502d07b5de45d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09502d07b5de45d8)]
    fn reference_09502d07b5de45d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09502d07b5de45d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09503107b5de4ca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09503107B5DE4CA4,
        GROUP_NAME,
        "count_javascript_w_09503107b5de4ca4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::space_run(args = (8usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::alternating(args = (10usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09503107b5de4ca4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09503107b5de4ca4)]
    fn native_09503107b5de4ca4(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09503107b5de4ca4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09503107b5de4ca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09503107B5DE4CA4, GROUP_NAME, "count_rust_w_09503107b5de4ca4")]
    #[bench::empty(args = (0usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09503107b5de4ca4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09503107b5de4ca4)]
    fn rust_09503107b5de4ca4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09503107b5de4ca4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09503107b5de4ca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09503107B5DE4CA4,
        GROUP_NAME,
        "count_rust_w_09503107b5de4ca4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09503107b5de4ca4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09503107b5de4ca4)]
    fn reference_09503107b5de4ca4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09503107b5de4ca4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09504407b5de6ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09504407B5DE6CED,
        GROUP_NAME,
        "count_javascript_d_09504407b5de6ced"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09504407b5de6ced)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09504407b5de6ced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09504407b5de6ced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09504407b5de6ced)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09504407b5de6ced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09504407b5de6ced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09504407b5de6ced)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09504407b5de6ced)]
    #[bench::space_run(args = (8usize), setup = setup_native_09504407b5de6ced)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09504407b5de6ced)]
    #[bench::alternating(args = (10usize), setup = setup_native_09504407b5de6ced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09504407b5de6ced)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09504407b5de6ced)]
    fn native_09504407b5de6ced(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09504407b5de6ced"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09504407b5de6ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09504407B5DE6CED, GROUP_NAME, "count_rust_d_09504407b5de6ced")]
    #[bench::empty(args = (0usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09504407b5de6ced)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09504407b5de6ced)]
    fn rust_09504407b5de6ced(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09504407b5de6ced"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09504407b5de6ced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09504407B5DE6CED,
        GROUP_NAME,
        "count_rust_d_09504407b5de6ced"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09504407b5de6ced)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09504407b5de6ced)]
    fn reference_09504407b5de6ced(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09504407b5de6ced"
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
                criterion::BenchmarkId::new(RUST_77969FDD6031B2B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77969fdd6031b2b4(regime);
                    bencher.iter(|| rust_77969fdd6031b2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77969FDD6031B2B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77969fdd6031b2b4(regime);
                    bencher.iter(|| reference_77969fdd6031b2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5013033CC345180D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5013033cc345180d(regime);
                    bencher.iter(|| native_5013033cc345180d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5013033CC345180D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5013033cc345180d(regime);
                    bencher.iter(|| rust_5013033cc345180d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5013033CC345180D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5013033cc345180d(regime);
                    bencher.iter(|| reference_5013033cc345180d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26CBF23F29B2A025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26cbf23f29b2a025(regime);
                    bencher.iter(|| native_26cbf23f29b2a025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26CBF23F29B2A025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26cbf23f29b2a025(regime);
                    bencher.iter(|| rust_26cbf23f29b2a025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26CBF23F29B2A025.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26cbf23f29b2a025(regime);
                    bencher.iter(|| reference_26cbf23f29b2a025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82F882730CC05013.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82f882730cc05013(regime);
                    bencher.iter(|| rust_82f882730cc05013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82F882730CC05013.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82f882730cc05013(regime);
                    bencher.iter(|| reference_82f882730cc05013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC2E2697C1BE589E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac2e2697c1be589e(regime);
                    bencher.iter(|| rust_ac2e2697c1be589e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC2E2697C1BE589E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac2e2697c1be589e(regime);
                    bencher.iter(|| reference_ac2e2697c1be589e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1EEFF1A090CE1E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1eeff1a090ce1e1(regime);
                    bencher.iter(|| native_b1eeff1a090ce1e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1EEFF1A090CE1E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1eeff1a090ce1e1(regime);
                    bencher.iter(|| rust_b1eeff1a090ce1e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1EEFF1A090CE1E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1eeff1a090ce1e1(regime);
                    bencher.iter(|| reference_b1eeff1a090ce1e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73A797CBB42537DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73a797cbb42537dc(regime);
                    bencher.iter(|| native_73a797cbb42537dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73A797CBB42537DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73a797cbb42537dc(regime);
                    bencher.iter(|| rust_73a797cbb42537dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73A797CBB42537DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73a797cbb42537dc(regime);
                    bencher.iter(|| reference_73a797cbb42537dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_740D31C87FA5C914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_740d31c87fa5c914(regime);
                    bencher.iter(|| rust_740d31c87fa5c914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_740D31C87FA5C914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_740d31c87fa5c914(regime);
                    bencher.iter(|| reference_740d31c87fa5c914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BA2B980DE069A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ba2b980de069a9d(regime);
                    bencher.iter(|| native_9ba2b980de069a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BA2B980DE069A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ba2b980de069a9d(regime);
                    bencher.iter(|| rust_9ba2b980de069a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BA2B980DE069A9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ba2b980de069a9d(regime);
                    bencher.iter(|| reference_9ba2b980de069a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_293B0B36AFD68AC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_293b0b36afd68ac1(regime);
                    bencher.iter(|| native_293b0b36afd68ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_293B0B36AFD68AC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_293b0b36afd68ac1(regime);
                    bencher.iter(|| rust_293b0b36afd68ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_293B0B36AFD68AC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_293b0b36afd68ac1(regime);
                    bencher.iter(|| reference_293b0b36afd68ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48789BB148A3C374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48789bb148a3c374(regime);
                    bencher.iter(|| native_48789bb148a3c374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48789BB148A3C374.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48789bb148a3c374(regime);
                    bencher.iter(|| rust_48789bb148a3c374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48789BB148A3C374.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48789bb148a3c374(regime);
                    bencher.iter(|| reference_48789bb148a3c374(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7CC559D22F1E1560.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7cc559d22f1e1560(regime);
                    bencher.iter(|| native_7cc559d22f1e1560(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CC559D22F1E1560.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cc559d22f1e1560(regime);
                    bencher.iter(|| rust_7cc559d22f1e1560(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CC559D22F1E1560.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cc559d22f1e1560(regime);
                    bencher.iter(|| reference_7cc559d22f1e1560(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8738ACF9B131964.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8738acf9b131964(regime);
                    bencher.iter(|| rust_a8738acf9b131964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8738ACF9B131964.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8738acf9b131964(regime);
                    bencher.iter(|| reference_a8738acf9b131964(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDC486389F19AD36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdc486389f19ad36(regime);
                    bencher.iter(|| native_bdc486389f19ad36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC486389F19AD36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc486389f19ad36(regime);
                    bencher.iter(|| rust_bdc486389f19ad36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC486389F19AD36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc486389f19ad36(regime);
                    bencher.iter(|| reference_bdc486389f19ad36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D38E652659E7B37D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d38e652659e7b37d(regime);
                    bencher.iter(|| native_d38e652659e7b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D38E652659E7B37D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d38e652659e7b37d(regime);
                    bencher.iter(|| rust_d38e652659e7b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D38E652659E7B37D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d38e652659e7b37d(regime);
                    bencher.iter(|| reference_d38e652659e7b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06501B452AF06ED5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06501b452af06ed5(regime);
                    bencher.iter(|| native_06501b452af06ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06501B452AF06ED5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06501b452af06ed5(regime);
                    bencher.iter(|| rust_06501b452af06ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06501B452AF06ED5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06501b452af06ed5(regime);
                    bencher.iter(|| reference_06501b452af06ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07D01807B497E742.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07d01807b497e742(regime);
                    bencher.iter(|| native_07d01807b497e742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07D01807B497E742.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07d01807b497e742(regime);
                    bencher.iter(|| rust_07d01807b497e742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07D01807B497E742.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07d01807b497e742(regime);
                    bencher.iter(|| reference_07d01807b497e742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49A4C93CC042B5ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49a4c93cc042b5ed(regime);
                    bencher.iter(|| native_49a4c93cc042b5ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49A4C93CC042B5ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49a4c93cc042b5ed(regime);
                    bencher.iter(|| rust_49a4c93cc042b5ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49A4C93CC042B5ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49a4c93cc042b5ed(regime);
                    bencher.iter(|| reference_49a4c93cc042b5ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64C1D5B6E6E335ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64c1d5b6e6e335ed(regime);
                    bencher.iter(|| native_64c1d5b6e6e335ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64C1D5B6E6E335ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64c1d5b6e6e335ed(regime);
                    bencher.iter(|| rust_64c1d5b6e6e335ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64C1D5B6E6E335ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64c1d5b6e6e335ed(regime);
                    bencher.iter(|| reference_64c1d5b6e6e335ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71B4BEE48DB9C9B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71b4bee48db9c9b5(regime);
                    bencher.iter(|| rust_71b4bee48db9c9b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71B4BEE48DB9C9B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71b4bee48db9c9b5(regime);
                    bencher.iter(|| reference_71b4bee48db9c9b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87B30ED860F011CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87b30ed860f011cf(regime);
                    bencher.iter(|| native_87b30ed860f011cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87B30ED860F011CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87b30ed860f011cf(regime);
                    bencher.iter(|| rust_87b30ed860f011cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87B30ED860F011CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87b30ed860f011cf(regime);
                    bencher.iter(|| reference_87b30ed860f011cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2F0E1A4FD9C7455.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2f0e1a4fd9c7455(regime);
                    bencher.iter(|| native_c2f0e1a4fd9c7455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2F0E1A4FD9C7455.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2f0e1a4fd9c7455(regime);
                    bencher.iter(|| rust_c2f0e1a4fd9c7455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2F0E1A4FD9C7455.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2f0e1a4fd9c7455(regime);
                    bencher.iter(|| reference_c2f0e1a4fd9c7455(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEB01A17DE471E01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_deb01a17de471e01(regime);
                    bencher.iter(|| native_deb01a17de471e01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEB01A17DE471E01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_deb01a17de471e01(regime);
                    bencher.iter(|| rust_deb01a17de471e01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEB01A17DE471E01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_deb01a17de471e01(regime);
                    bencher.iter(|| reference_deb01a17de471e01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2C99FC4F22619B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2c99fc4f22619b3(regime);
                    bencher.iter(|| native_e2c99fc4f22619b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2C99FC4F22619B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2c99fc4f22619b3(regime);
                    bencher.iter(|| rust_e2c99fc4f22619b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2C99FC4F22619B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2c99fc4f22619b3(regime);
                    bencher.iter(|| reference_e2c99fc4f22619b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46544AF59736A841.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46544af59736a841(regime);
                    bencher.iter(|| native_46544af59736a841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46544AF59736A841.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46544af59736a841(regime);
                    bencher.iter(|| rust_46544af59736a841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46544AF59736A841.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46544af59736a841(regime);
                    bencher.iter(|| reference_46544af59736a841(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C9D943E95085F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c9d943e95085f6c(regime);
                    bencher.iter(|| native_8c9d943e95085f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C9D943E95085F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c9d943e95085f6c(regime);
                    bencher.iter(|| rust_8c9d943e95085f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C9D943E95085F6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c9d943e95085f6c(regime);
                    bencher.iter(|| reference_8c9d943e95085f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_004337AC73FC0749.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_004337ac73fc0749(regime);
                    bencher.iter(|| native_004337ac73fc0749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_004337AC73FC0749.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_004337ac73fc0749(regime);
                    bencher.iter(|| rust_004337ac73fc0749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_004337AC73FC0749.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_004337ac73fc0749(regime);
                    bencher.iter(|| reference_004337ac73fc0749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02BD0A44CF2209A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02bd0a44cf2209a4(regime);
                    bencher.iter(|| native_02bd0a44cf2209a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02BD0A44CF2209A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02bd0a44cf2209a4(regime);
                    bencher.iter(|| rust_02bd0a44cf2209a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02BD0A44CF2209A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02bd0a44cf2209a4(regime);
                    bencher.iter(|| reference_02bd0a44cf2209a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05EC9028411592DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05ec9028411592dd(regime);
                    bencher.iter(|| rust_05ec9028411592dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05EC9028411592DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05ec9028411592dd(regime);
                    bencher.iter(|| reference_05ec9028411592dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09502D07B5DE45D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09502d07b5de45d8(regime);
                    bencher.iter(|| native_09502d07b5de45d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09502D07B5DE45D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09502d07b5de45d8(regime);
                    bencher.iter(|| rust_09502d07b5de45d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09502D07B5DE45D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09502d07b5de45d8(regime);
                    bencher.iter(|| reference_09502d07b5de45d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09503107B5DE4CA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09503107b5de4ca4(regime);
                    bencher.iter(|| native_09503107b5de4ca4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09503107B5DE4CA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09503107b5de4ca4(regime);
                    bencher.iter(|| rust_09503107b5de4ca4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09503107B5DE4CA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09503107b5de4ca4(regime);
                    bencher.iter(|| reference_09503107b5de4ca4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09504407B5DE6CED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09504407b5de6ced(regime);
                    bencher.iter(|| native_09504407b5de6ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09504407B5DE6CED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09504407b5de6ced(regime);
                    bencher.iter(|| rust_09504407b5de6ced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09504407B5DE6CED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09504407b5de6ced(regime);
                    bencher.iter(|| reference_09504407b5de6ced(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_77969FDD6031B2B4 , REFERENCE_77969FDD6031B2B4 , NATIVE_5013033CC345180D , RUST_5013033CC345180D , REFERENCE_5013033CC345180D , NATIVE_26CBF23F29B2A025 , RUST_26CBF23F29B2A025 , REFERENCE_26CBF23F29B2A025 , RUST_82F882730CC05013 , REFERENCE_82F882730CC05013 , RUST_AC2E2697C1BE589E , REFERENCE_AC2E2697C1BE589E , NATIVE_B1EEFF1A090CE1E1 , RUST_B1EEFF1A090CE1E1 , REFERENCE_B1EEFF1A090CE1E1 , NATIVE_73A797CBB42537DC , RUST_73A797CBB42537DC , REFERENCE_73A797CBB42537DC , RUST_740D31C87FA5C914 , REFERENCE_740D31C87FA5C914 , NATIVE_9BA2B980DE069A9D , RUST_9BA2B980DE069A9D , REFERENCE_9BA2B980DE069A9D , NATIVE_293B0B36AFD68AC1 , RUST_293B0B36AFD68AC1 , REFERENCE_293B0B36AFD68AC1 , NATIVE_48789BB148A3C374 , RUST_48789BB148A3C374 , REFERENCE_48789BB148A3C374 , NATIVE_7CC559D22F1E1560 , RUST_7CC559D22F1E1560 , REFERENCE_7CC559D22F1E1560 , RUST_A8738ACF9B131964 , REFERENCE_A8738ACF9B131964 , NATIVE_BDC486389F19AD36 , RUST_BDC486389F19AD36 , REFERENCE_BDC486389F19AD36 , NATIVE_D38E652659E7B37D , RUST_D38E652659E7B37D , REFERENCE_D38E652659E7B37D , NATIVE_06501B452AF06ED5 , RUST_06501B452AF06ED5 , REFERENCE_06501B452AF06ED5 , NATIVE_07D01807B497E742 , RUST_07D01807B497E742 , REFERENCE_07D01807B497E742 , NATIVE_49A4C93CC042B5ED , RUST_49A4C93CC042B5ED , REFERENCE_49A4C93CC042B5ED , NATIVE_64C1D5B6E6E335ED , RUST_64C1D5B6E6E335ED , REFERENCE_64C1D5B6E6E335ED , RUST_71B4BEE48DB9C9B5 , REFERENCE_71B4BEE48DB9C9B5 , NATIVE_87B30ED860F011CF , RUST_87B30ED860F011CF , REFERENCE_87B30ED860F011CF , NATIVE_C2F0E1A4FD9C7455 , RUST_C2F0E1A4FD9C7455 , REFERENCE_C2F0E1A4FD9C7455 , NATIVE_DEB01A17DE471E01 , RUST_DEB01A17DE471E01 , REFERENCE_DEB01A17DE471E01 , NATIVE_E2C99FC4F22619B3 , RUST_E2C99FC4F22619B3 , REFERENCE_E2C99FC4F22619B3 , NATIVE_46544AF59736A841 , RUST_46544AF59736A841 , REFERENCE_46544AF59736A841 , NATIVE_8C9D943E95085F6C , RUST_8C9D943E95085F6C , REFERENCE_8C9D943E95085F6C , NATIVE_004337AC73FC0749 , RUST_004337AC73FC0749 , REFERENCE_004337AC73FC0749 , NATIVE_02BD0A44CF2209A4 , RUST_02BD0A44CF2209A4 , REFERENCE_02BD0A44CF2209A4 , RUST_05EC9028411592DD , REFERENCE_05EC9028411592DD , NATIVE_09502D07B5DE45D8 , RUST_09502D07B5DE45D8 , REFERENCE_09502D07B5DE45D8 , NATIVE_09503107B5DE4CA4 , RUST_09503107B5DE4CA4 , REFERENCE_09503107B5DE4CA4 , NATIVE_09504407B5DE6CED , RUST_09504407B5DE6CED , REFERENCE_09504407B5DE6CED] , } , } ,);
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
