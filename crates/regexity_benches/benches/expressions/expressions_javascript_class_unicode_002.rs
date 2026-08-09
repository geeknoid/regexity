//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_unicode_002";
regexity::regex!(Native0, "[\\n↵]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\\n↵]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[\\w$-]", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[\\w$-]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^-_a-z0-9]", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^-_a-z0-9]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^\\r\\n]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^\\r\\n]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\"$\\t\\p{C}]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\"$\\t\\p{C}]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[\\u0000-\\u0008\\u000b-\\u000c\\u000e-\\u001f\\u007f-\\u0084\\u0086-\\u009f]",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[\\u0000-\\u0008\\u000b-\\u000c\\u000e-\\u001f\\u007f-\\u0084\\u0086-\\u009f]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[\\xc0-\\xd6\\xd8-\\xf6\\xf8-\\xff\\u0100-\\u017f]",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[\\xc0-\\xd6\\xd8-\\xf6\\xf8-\\xff\\u0100-\\u017f]",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\\w\\.]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\\w\\.]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[\\u2028\\u2029]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[\\u2028\\u2029]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\u2028|\\u2029", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\u2028|\\u2029", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[{}\\s]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[{}\\s]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^\\w\\s]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^\\w\\s]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^a-zA-Z]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^a-zA-Z]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[\\\\\"\\x00-\\x1f\\x7f-\\x9f]",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\\\\"\\x00-\\x1f\\x7f-\\x9f]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^\\n\\r]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^\\n\\r]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[^\\w$]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[^\\w$]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[\\w\\-%@]", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[\\w\\-%@]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[()=,{}\\[\\]\\/\\s]", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[()=,{}\\[\\]\\/\\s]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[^A-Za-z0-9\\+\\/\\=]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[^A-Za-z0-9\\+\\/\\=]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[\\u200b\\u00ad]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[\\u200b\\u00ad]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[\\x10-\\x1F\\x7F-\\x9F]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[\\x10-\\x1F\\x7F-\\x9F]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "[\\f\\v\\u0085\\ufeff\\u00a0\\u1680\\u180e\\u2000\\u2001\\u2002\\u2003\\u2004\\u2005\\u2006\\u2007\\u2008\\u2009\\u200a\\u200b\\u202f\\u205f\\u3000\\u2028\\u2029]",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "[\\f\\v\\u0085\\ufeff\\u00a0\\u1680\\u180e\\u2000\\u2001\\u2002\\u2003\\u2004\\u2005\\u2006\\u2007\\u2008\\u2009\\u200a\\u200b\\u202f\\u205f\\u3000\\u2028\\u2029]",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "[\\x00-\\x08\\x0c\\x0e-\\x1f\\x7f-\\x9f]",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "[\\x00-\\x08\\x0c\\x0e-\\x1f\\x7f-\\x9f]",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "[\\u0000-\\u001F\\u007F-\\u009F\\u00A0]",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "[\\u0000-\\u001F\\u007F-\\u009F\\u00A0]",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^0-9]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^0-9]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\p{L}", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\p{L}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[\\u0000-\\u0008\\u000B\\u000C\\u000E-\\u001F\\u007F-\\u009F]",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[\\u0000-\\u0008\\u000B\\u000C\\u000E-\\u001F\\u007F-\\u009F]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "[\\n\\r'\\\\\\u2028\\u2029]",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[\\n\\r'\\\\\\u2028\\u2029]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^\\t\\n\\f\\r \\u0000]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^\\t\\n\\f\\r \\u0000]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[A-Za-z_$\\xA0-\\uFFFF]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[A-Za-z_$\\xA0-\\uFFFF]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^_$0-9]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^_$0-9]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "[\\u0000-\\u001F\\u007F-\\u009F\\u00AD\\u0600-\\u0605\\u061C\\u06DD\\u070F\\u0890\\u0891\\u08E2\\u180E\\u200B-\\u200F\\u202A-\\u202E\\u2060-\\u2064\\u2066-\\u206F\\uFEFF\\uFFF9-\\uFFFB\\u{110BD}\\u{110CD}\\u{13430}-\\u{1343F}\\u{1BCA0}-\\u{1BCA3}\\u{1D173}-\\u{1D17A}\\u{E0001}\\u{E0020}-\\u{E007F}]",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "[\\u0000-\\u001F\\u007F-\\u009F\\u00AD\\u0600-\\u0605\\u061C\\u06DD\\u070F\\u0890\\u0891\\u08E2\\u180E\\u200B-\\u200F\\u202A-\\u202E\\u2060-\\u2064\\u2066-\\u206F\\uFEFF\\uFFF9-\\uFFFB\\u{110BD}\\u{110CD}\\u{13430}-\\u{1343F}\\u{1BCA0}-\\u{1BCA3}\\u{1D173}-\\u{1D17A}\\u{E0001}\\u{E0020}-\\u{E007F}]",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5691usize,
        id: "5bf96404913fa3f2",
        pattern: "[\\n↵]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 5787usize,
        id: "6064c96f06939edb",
        pattern: "[\\w$-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/core/utils.ts",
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
        index: 5881usize,
        id: "6334c01b19a3e909",
        pattern: "[^-_a-z0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 5999usize,
        id: "6698ce3999e515e7",
        pattern: "[^\\r\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/frontmatter.ts",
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
        index: 5325usize,
        id: "76e7ad5a704e5c3c",
        pattern: "[\"$\\t\\p{C}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/shell.ts",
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
        index: 5767usize,
        id: "76f4f49711536997",
        pattern: "[\\u0000-\\u0008\\u000b-\\u000c\\u000e-\\u001f\\u007f-\\u0084\\u0086-\\u009f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/junit.ts",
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
        index: 5844usize,
        id: "79d85432d26ea6bf",
        pattern: "[\\xc0-\\xd6\\xd8-\\xf6\\xf8-\\xff\\u0100-\\u017f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 5798usize,
        id: "7b25916df3ae2698",
        pattern: "[\\w\\.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Script.js",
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
        index: 5781usize,
        id: "7e00b7bd8fda6050",
        pattern: "[\\u2028\\u2029]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-irregular-whitespace.js",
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
        index: 8378usize,
        id: "8099de44bff49eaa",
        pattern: "\\u2028|\\u2029",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/json/JsonGenerator.js",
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
        index: 6221usize,
        id: "813e0f44a40e4fba",
        pattern: "[{}\\s]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 6025usize,
        id: "84b97c634770955f",
        pattern: "[^\\w\\s]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/core/utils.ts",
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
        index: 6108usize,
        id: "8841ad4e96257643",
        pattern: "[^a-zA-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/rehype-analyze-astro-metadata.ts",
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
        index: 5646usize,
        id: "8a1009309917e816",
        pattern: "[\\\\\"\\x00-\\x1f\\x7f-\\x9f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 5986usize,
        id: "8b7acf22437a5e67",
        pattern: "[^\\n\\r]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/skip.js",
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
        index: 6012usize,
        id: "8d76b9dc54690aaa",
        pattern: "[^\\w$]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 5796usize,
        id: "8e01c5f38b027f94",
        pattern: "[\\w\\-%@]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 5391usize,
        id: "8ed9e7f7cb3e30e1",
        pattern: "[()=,{}\\[\\]\\/\\s]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 5938usize,
        id: "91f3c866ffbbfdc8",
        pattern: "[^A-Za-z0-9\\+\\/\\=]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-libzip/sources/libzipAsync.js",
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
        index: 5780usize,
        id: "95b7d6496f98b6be",
        pattern: "[\\u200b\\u00ad]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/roleUtils.ts",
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
        index: 5833usize,
        id: "9c722a0b560ce3fb",
        pattern: "[\\x10-\\x1F\\x7F-\\x9F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/resolution.js",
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
        index: 5678usize,
        id: "a55ecfb08660ce18",
        pattern: "[\\f\\v\\u0085\\ufeff\\u00a0\\u1680\\u180e\\u2000\\u2001\\u2002\\u2003\\u2004\\u2005\\u2006\\u2007\\u2008\\u2009\\u200a\\u200b\\u202f\\u205f\\u3000\\u2028\\u2029]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-irregular-whitespace.js",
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
        index: 5805usize,
        id: "a648125c47d3856f",
        pattern: "[\\x00-\\x08\\x0c\\x0e-\\x1f\\x7f-\\x9f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/format.js",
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
        index: 5771usize,
        id: "af8f5751dd6cefb6",
        pattern: "[\\u0000-\\u001F\\u007F-\\u009F\\u00A0]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5910usize,
        id: "b13d7f3716a97141",
        pattern: "[^0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/engine.io/lib/transports/polling-jsonp.ts",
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
        index: 8117usize,
        id: "b9a0ec6473d31351",
        pattern: "\\p{L}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/capitalized-comments.js",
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
        index: 5765usize,
        id: "ba61188d09f0a31f",
        pattern: "[\\u0000-\\u0008\\u000B\\u000C\\u000E-\\u001F\\u007F-\\u009F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-diff/src/escapeControlCharacters.ts",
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
        index: 5685usize,
        id: "babfcab2bf392197",
        pattern: "[\\n\\r'\\\\\\u2028\\u2029]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/escapeId.ts",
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
        index: 6004usize,
        id: "bd36f3195daa5110",
        pattern: "[^\\t\\n\\f\\r \\u0000]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5597usize,
        id: "be8fcd99f62d5547",
        pattern: "[A-Za-z_$\\xA0-\\uFFFF]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
        index: 6045usize,
        id: "c9b8cb914703b30a",
        pattern: "[^_$0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/object-shorthand.js",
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
        index: 5772usize,
        id: "d54c46d2641f8cb6",
        pattern: "[\\u0000-\\u001F\\u007F-\\u009F\\u00AD\\u0600-\\u0605\\u061C\\u06DD\\u070F\\u0890\\u0891\\u08E2\\u180E\\u200B-\\u200F\\u202A-\\u202E\\u2060-\\u2064\\u2066-\\u206F\\uFEFF\\uFFF9-\\uFFFB\\u{110BD}\\u{110CD}\\u{13430}-\\u{1343F}\\u{1BCA0}-\\u{1BCA3}\\u{1D173}-\\u{1D17A}\\u{E0001}\\u{E0020}-\\u{E007F}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/text/sanitize/src/index.ts",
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
    fn setup_rust_5bf96404913fa3f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5BF96404913FA3F2, GROUP_NAME, "count_rust_n_5bf96404913fa3f2")]
    #[bench::empty(args = (0usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bf96404913fa3f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bf96404913fa3f2)]
    fn rust_5bf96404913fa3f2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bf96404913fa3f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bf96404913fa3f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BF96404913FA3F2,
        GROUP_NAME,
        "count_rust_n_5bf96404913fa3f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bf96404913fa3f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bf96404913fa3f2)]
    fn reference_5bf96404913fa3f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bf96404913fa3f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6064c96f06939edb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6064C96F06939EDB,
        GROUP_NAME,
        "count_javascript_w_6064c96f06939edb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6064c96f06939edb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6064c96f06939edb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6064c96f06939edb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6064c96f06939edb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6064c96f06939edb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6064c96f06939edb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6064c96f06939edb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6064c96f06939edb)]
    #[bench::space_run(args = (8usize), setup = setup_native_6064c96f06939edb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6064c96f06939edb)]
    #[bench::alternating(args = (10usize), setup = setup_native_6064c96f06939edb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6064c96f06939edb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6064c96f06939edb)]
    fn native_6064c96f06939edb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6064c96f06939edb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6064c96f06939edb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6064C96F06939EDB, GROUP_NAME, "count_rust_w_6064c96f06939edb")]
    #[bench::empty(args = (0usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6064c96f06939edb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6064c96f06939edb)]
    fn rust_6064c96f06939edb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6064c96f06939edb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6064c96f06939edb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6064C96F06939EDB,
        GROUP_NAME,
        "count_rust_w_6064c96f06939edb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6064c96f06939edb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6064c96f06939edb)]
    fn reference_6064c96f06939edb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6064c96f06939edb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6334c01b19a3e909(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6334C01B19A3E909,
        GROUP_NAME,
        "count_rust_a_z0_9_6334c01b19a3e909"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6334c01b19a3e909)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6334c01b19a3e909)]
    fn rust_6334c01b19a3e909(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6334c01b19a3e909"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6334c01b19a3e909(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6334C01B19A3E909,
        GROUP_NAME,
        "count_rust_a_z0_9_6334c01b19a3e909"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6334c01b19a3e909)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6334c01b19a3e909)]
    fn reference_6334c01b19a3e909(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6334c01b19a3e909"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6698ce3999e515e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6698CE3999E515E7, GROUP_NAME, "count_rust_r_n_6698ce3999e515e7")]
    #[bench::empty(args = (0usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6698ce3999e515e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6698ce3999e515e7)]
    fn rust_6698ce3999e515e7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6698ce3999e515e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6698ce3999e515e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6698CE3999E515E7,
        GROUP_NAME,
        "count_rust_r_n_6698ce3999e515e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6698ce3999e515e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6698ce3999e515e7)]
    fn reference_6698ce3999e515e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6698ce3999e515e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76e7ad5a704e5c3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76E7AD5A704E5C3C, GROUP_NAME, "count_rust_t_p_c_76e7ad5a704e5c3c")]
    #[bench::empty(args = (0usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76e7ad5a704e5c3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76e7ad5a704e5c3c)]
    fn rust_76e7ad5a704e5c3c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76e7ad5a704e5c3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76e7ad5a704e5c3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76E7AD5A704E5C3C,
        GROUP_NAME,
        "count_rust_t_p_c_76e7ad5a704e5c3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76e7ad5a704e5c3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76e7ad5a704e5c3c)]
    fn reference_76e7ad5a704e5c3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76e7ad5a704e5c3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76f4f49711536997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76F4F49711536997,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000b_u000c_76f4f49711536997"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76f4f49711536997)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76f4f49711536997)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76f4f49711536997)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76f4f49711536997)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76f4f49711536997)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76f4f49711536997)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76f4f49711536997)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76f4f49711536997)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76f4f49711536997)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76f4f49711536997)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76f4f49711536997)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76f4f49711536997)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76f4f49711536997)]
    fn rust_76f4f49711536997(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76f4f49711536997"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76f4f49711536997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76F4F49711536997,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000b_u000c_76f4f49711536997"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76f4f49711536997)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76f4f49711536997)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76f4f49711536997)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76f4f49711536997)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76f4f49711536997)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76f4f49711536997)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76f4f49711536997)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76f4f49711536997)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76f4f49711536997)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76f4f49711536997)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76f4f49711536997)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76f4f49711536997)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76f4f49711536997)]
    fn reference_76f4f49711536997(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76f4f49711536997"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79d85432d26ea6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79D85432D26EA6BF,
        GROUP_NAME,
        "count_rust_xc0_xd6_xd8_xf6_79d85432d26ea6bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79d85432d26ea6bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79d85432d26ea6bf)]
    fn rust_79d85432d26ea6bf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79d85432d26ea6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79d85432d26ea6bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79D85432D26EA6BF,
        GROUP_NAME,
        "count_rust_xc0_xd6_xd8_xf6_79d85432d26ea6bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79d85432d26ea6bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79d85432d26ea6bf)]
    fn reference_79d85432d26ea6bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79d85432d26ea6bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b25916df3ae2698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B25916DF3AE2698,
        GROUP_NAME,
        "count_javascript_w_7b25916df3ae2698"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b25916df3ae2698)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b25916df3ae2698)]
    fn native_7b25916df3ae2698(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b25916df3ae2698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b25916df3ae2698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B25916DF3AE2698, GROUP_NAME, "count_rust_w_7b25916df3ae2698")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b25916df3ae2698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b25916df3ae2698)]
    fn rust_7b25916df3ae2698(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b25916df3ae2698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b25916df3ae2698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B25916DF3AE2698,
        GROUP_NAME,
        "count_rust_w_7b25916df3ae2698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b25916df3ae2698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b25916df3ae2698)]
    fn reference_7b25916df3ae2698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b25916df3ae2698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e00b7bd8fda6050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E00B7BD8FDA6050,
        GROUP_NAME,
        "count_rust_u2028_u2029_7e00b7bd8fda6050"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e00b7bd8fda6050)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e00b7bd8fda6050)]
    fn rust_7e00b7bd8fda6050(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e00b7bd8fda6050"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e00b7bd8fda6050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E00B7BD8FDA6050,
        GROUP_NAME,
        "count_rust_u2028_u2029_7e00b7bd8fda6050"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e00b7bd8fda6050)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e00b7bd8fda6050)]
    fn reference_7e00b7bd8fda6050(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e00b7bd8fda6050"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8099de44bff49eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8099DE44BFF49EAA,
        GROUP_NAME,
        "count_rust_u2028_u2029_8099de44bff49eaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8099de44bff49eaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8099de44bff49eaa)]
    fn rust_8099de44bff49eaa(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8099de44bff49eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8099de44bff49eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8099DE44BFF49EAA,
        GROUP_NAME,
        "count_rust_u2028_u2029_8099de44bff49eaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8099de44bff49eaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8099de44bff49eaa)]
    fn reference_8099de44bff49eaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8099de44bff49eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_813e0f44a40e4fba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_813E0F44A40E4FBA,
        GROUP_NAME,
        "count_javascript_s_813e0f44a40e4fba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::space_run(args = (8usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::alternating(args = (10usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_813e0f44a40e4fba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_813e0f44a40e4fba)]
    fn native_813e0f44a40e4fba(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_813e0f44a40e4fba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_813e0f44a40e4fba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_813E0F44A40E4FBA, GROUP_NAME, "count_rust_s_813e0f44a40e4fba")]
    #[bench::empty(args = (0usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_813e0f44a40e4fba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_813e0f44a40e4fba)]
    fn rust_813e0f44a40e4fba(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_813e0f44a40e4fba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_813e0f44a40e4fba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_813E0F44A40E4FBA,
        GROUP_NAME,
        "count_rust_s_813e0f44a40e4fba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_813e0f44a40e4fba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_813e0f44a40e4fba)]
    fn reference_813e0f44a40e4fba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_813e0f44a40e4fba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84b97c634770955f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84B97C634770955F,
        GROUP_NAME,
        "count_javascript_w_s_84b97c634770955f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84b97c634770955f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84b97c634770955f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84b97c634770955f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84b97c634770955f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84b97c634770955f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84b97c634770955f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84b97c634770955f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84b97c634770955f)]
    #[bench::space_run(args = (8usize), setup = setup_native_84b97c634770955f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84b97c634770955f)]
    #[bench::alternating(args = (10usize), setup = setup_native_84b97c634770955f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84b97c634770955f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84b97c634770955f)]
    fn native_84b97c634770955f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84b97c634770955f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84b97c634770955f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_84B97C634770955F, GROUP_NAME, "count_rust_w_s_84b97c634770955f")]
    #[bench::empty(args = (0usize), setup = setup_rust_84b97c634770955f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84b97c634770955f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84b97c634770955f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84b97c634770955f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84b97c634770955f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84b97c634770955f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84b97c634770955f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84b97c634770955f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84b97c634770955f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84b97c634770955f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84b97c634770955f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84b97c634770955f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84b97c634770955f)]
    fn rust_84b97c634770955f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84b97c634770955f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84b97c634770955f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84B97C634770955F,
        GROUP_NAME,
        "count_rust_w_s_84b97c634770955f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84b97c634770955f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84b97c634770955f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84b97c634770955f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84b97c634770955f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84b97c634770955f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84b97c634770955f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84b97c634770955f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84b97c634770955f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84b97c634770955f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84b97c634770955f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84b97c634770955f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84b97c634770955f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84b97c634770955f)]
    fn reference_84b97c634770955f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84b97c634770955f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8841ad4e96257643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8841AD4E96257643,
        GROUP_NAME,
        "count_rust_a_za_z_8841ad4e96257643"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8841ad4e96257643)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8841ad4e96257643)]
    fn rust_8841ad4e96257643(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8841ad4e96257643"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8841ad4e96257643(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8841AD4E96257643,
        GROUP_NAME,
        "count_rust_a_za_z_8841ad4e96257643"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8841ad4e96257643)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8841ad4e96257643)]
    fn reference_8841ad4e96257643(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8841ad4e96257643"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a1009309917e816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A1009309917E816,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_x9f_8a1009309917e816"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a1009309917e816)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a1009309917e816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a1009309917e816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a1009309917e816)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a1009309917e816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a1009309917e816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a1009309917e816)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a1009309917e816)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a1009309917e816)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a1009309917e816)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a1009309917e816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a1009309917e816)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a1009309917e816)]
    fn rust_8a1009309917e816(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a1009309917e816"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a1009309917e816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A1009309917E816,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_x9f_8a1009309917e816"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a1009309917e816)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a1009309917e816)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a1009309917e816)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a1009309917e816)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a1009309917e816)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a1009309917e816)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a1009309917e816)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a1009309917e816)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a1009309917e816)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a1009309917e816)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a1009309917e816)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a1009309917e816)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a1009309917e816)]
    fn reference_8a1009309917e816(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a1009309917e816"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b7acf22437a5e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8B7ACF22437A5E67, GROUP_NAME, "count_rust_n_r_8b7acf22437a5e67")]
    #[bench::empty(args = (0usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b7acf22437a5e67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b7acf22437a5e67)]
    fn rust_8b7acf22437a5e67(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b7acf22437a5e67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b7acf22437a5e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B7ACF22437A5E67,
        GROUP_NAME,
        "count_rust_n_r_8b7acf22437a5e67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b7acf22437a5e67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b7acf22437a5e67)]
    fn reference_8b7acf22437a5e67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b7acf22437a5e67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d76b9dc54690aaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D76B9DC54690AAA,
        GROUP_NAME,
        "count_javascript_w_8d76b9dc54690aaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d76b9dc54690aaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d76b9dc54690aaa)]
    fn native_8d76b9dc54690aaa(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d76b9dc54690aaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d76b9dc54690aaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8D76B9DC54690AAA, GROUP_NAME, "count_rust_w_8d76b9dc54690aaa")]
    #[bench::empty(args = (0usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d76b9dc54690aaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d76b9dc54690aaa)]
    fn rust_8d76b9dc54690aaa(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d76b9dc54690aaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d76b9dc54690aaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D76B9DC54690AAA,
        GROUP_NAME,
        "count_rust_w_8d76b9dc54690aaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d76b9dc54690aaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d76b9dc54690aaa)]
    fn reference_8d76b9dc54690aaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d76b9dc54690aaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e01c5f38b027f94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E01C5F38B027F94,
        GROUP_NAME,
        "count_javascript_w_8e01c5f38b027f94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e01c5f38b027f94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e01c5f38b027f94)]
    fn native_8e01c5f38b027f94(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e01c5f38b027f94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e01c5f38b027f94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E01C5F38B027F94, GROUP_NAME, "count_rust_w_8e01c5f38b027f94")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e01c5f38b027f94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e01c5f38b027f94)]
    fn rust_8e01c5f38b027f94(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e01c5f38b027f94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e01c5f38b027f94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E01C5F38B027F94,
        GROUP_NAME,
        "count_rust_w_8e01c5f38b027f94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e01c5f38b027f94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e01c5f38b027f94)]
    fn reference_8e01c5f38b027f94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e01c5f38b027f94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ed9e7f7cb3e30e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8ED9E7F7CB3E30E1,
        GROUP_NAME,
        "count_javascript_s_8ed9e7f7cb3e30e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ed9e7f7cb3e30e1)]
    fn native_8ed9e7f7cb3e30e1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ed9e7f7cb3e30e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ed9e7f7cb3e30e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8ED9E7F7CB3E30E1, GROUP_NAME, "count_rust_s_8ed9e7f7cb3e30e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ed9e7f7cb3e30e1)]
    fn rust_8ed9e7f7cb3e30e1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ed9e7f7cb3e30e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ed9e7f7cb3e30e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8ED9E7F7CB3E30E1,
        GROUP_NAME,
        "count_rust_s_8ed9e7f7cb3e30e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ed9e7f7cb3e30e1)]
    fn reference_8ed9e7f7cb3e30e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ed9e7f7cb3e30e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91f3c866ffbbfdc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91F3C866FFBBFDC8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_91f3c866ffbbfdc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91f3c866ffbbfdc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91f3c866ffbbfdc8)]
    fn rust_91f3c866ffbbfdc8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91f3c866ffbbfdc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91f3c866ffbbfdc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91F3C866FFBBFDC8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_91f3c866ffbbfdc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91f3c866ffbbfdc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91f3c866ffbbfdc8)]
    fn reference_91f3c866ffbbfdc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91f3c866ffbbfdc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95b7d6496f98b6be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95B7D6496F98B6BE,
        GROUP_NAME,
        "count_rust_u200b_u00ad_95b7d6496f98b6be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95b7d6496f98b6be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95b7d6496f98b6be)]
    fn rust_95b7d6496f98b6be(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95b7d6496f98b6be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95b7d6496f98b6be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95B7D6496F98B6BE,
        GROUP_NAME,
        "count_rust_u200b_u00ad_95b7d6496f98b6be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95b7d6496f98b6be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95b7d6496f98b6be)]
    fn reference_95b7d6496f98b6be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95b7d6496f98b6be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c722a0b560ce3fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C722A0B560CE3FB,
        GROUP_NAME,
        "count_rust_x10_x1f_x7f_x9f_9c722a0b560ce3fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c722a0b560ce3fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c722a0b560ce3fb)]
    fn rust_9c722a0b560ce3fb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c722a0b560ce3fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c722a0b560ce3fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C722A0B560CE3FB,
        GROUP_NAME,
        "count_rust_x10_x1f_x7f_x9f_9c722a0b560ce3fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c722a0b560ce3fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c722a0b560ce3fb)]
    fn reference_9c722a0b560ce3fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c722a0b560ce3fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a55ecfb08660ce18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A55ECFB08660CE18,
        GROUP_NAME,
        "count_rust_f_v_u0085_ufeff_a55ecfb08660ce18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a55ecfb08660ce18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a55ecfb08660ce18)]
    fn rust_a55ecfb08660ce18(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a55ecfb08660ce18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a55ecfb08660ce18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A55ECFB08660CE18,
        GROUP_NAME,
        "count_rust_f_v_u0085_ufeff_a55ecfb08660ce18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a55ecfb08660ce18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a55ecfb08660ce18)]
    fn reference_a55ecfb08660ce18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a55ecfb08660ce18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a648125c47d3856f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A648125C47D3856F,
        GROUP_NAME,
        "count_rust_x00_x08_x0c_x0e_a648125c47d3856f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a648125c47d3856f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a648125c47d3856f)]
    fn rust_a648125c47d3856f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a648125c47d3856f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a648125c47d3856f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A648125C47D3856F,
        GROUP_NAME,
        "count_rust_x00_x08_x0c_x0e_a648125c47d3856f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a648125c47d3856f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a648125c47d3856f)]
    fn reference_a648125c47d3856f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a648125c47d3856f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af8f5751dd6cefb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF8F5751DD6CEFB6,
        GROUP_NAME,
        "count_rust_u0000_u001f_u007f_u009f_af8f5751dd6cefb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af8f5751dd6cefb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af8f5751dd6cefb6)]
    fn rust_af8f5751dd6cefb6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af8f5751dd6cefb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af8f5751dd6cefb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF8F5751DD6CEFB6,
        GROUP_NAME,
        "count_rust_u0000_u001f_u007f_u009f_af8f5751dd6cefb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af8f5751dd6cefb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af8f5751dd6cefb6)]
    fn reference_af8f5751dd6cefb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af8f5751dd6cefb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b13d7f3716a97141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B13D7F3716A97141, GROUP_NAME, "count_rust_0_9_b13d7f3716a97141")]
    #[bench::empty(args = (0usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b13d7f3716a97141)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b13d7f3716a97141)]
    fn rust_b13d7f3716a97141(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b13d7f3716a97141"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b13d7f3716a97141(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B13D7F3716A97141,
        GROUP_NAME,
        "count_rust_0_9_b13d7f3716a97141"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b13d7f3716a97141)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b13d7f3716a97141)]
    fn reference_b13d7f3716a97141(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b13d7f3716a97141"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9a0ec6473d31351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B9A0EC6473D31351, GROUP_NAME, "count_rust_p_l_b9a0ec6473d31351")]
    #[bench::empty(args = (0usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9a0ec6473d31351)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9a0ec6473d31351)]
    fn rust_b9a0ec6473d31351(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9a0ec6473d31351"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9a0ec6473d31351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9A0EC6473D31351,
        GROUP_NAME,
        "count_rust_p_l_b9a0ec6473d31351"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9a0ec6473d31351)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9a0ec6473d31351)]
    fn reference_b9a0ec6473d31351(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9a0ec6473d31351"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba61188d09f0a31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA61188D09F0A31F,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000b_u000c_ba61188d09f0a31f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba61188d09f0a31f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba61188d09f0a31f)]
    fn rust_ba61188d09f0a31f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba61188d09f0a31f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba61188d09f0a31f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA61188D09F0A31F,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000b_u000c_ba61188d09f0a31f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba61188d09f0a31f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba61188d09f0a31f)]
    fn reference_ba61188d09f0a31f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba61188d09f0a31f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_babfcab2bf392197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BABFCAB2BF392197,
        GROUP_NAME,
        "count_rust_n_r_u2028_u2029_babfcab2bf392197"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::space_run(args = (8usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::alternating(args = (10usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_babfcab2bf392197)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_babfcab2bf392197)]
    fn rust_babfcab2bf392197(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_babfcab2bf392197"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_babfcab2bf392197(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BABFCAB2BF392197,
        GROUP_NAME,
        "count_rust_n_r_u2028_u2029_babfcab2bf392197"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_babfcab2bf392197)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_babfcab2bf392197)]
    fn reference_babfcab2bf392197(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_babfcab2bf392197"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd36f3195daa5110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD36F3195DAA5110,
        GROUP_NAME,
        "count_rust_t_n_f_r_bd36f3195daa5110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd36f3195daa5110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd36f3195daa5110)]
    fn rust_bd36f3195daa5110(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd36f3195daa5110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd36f3195daa5110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD36F3195DAA5110,
        GROUP_NAME,
        "count_rust_t_n_f_r_bd36f3195daa5110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd36f3195daa5110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd36f3195daa5110)]
    fn reference_bd36f3195daa5110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd36f3195daa5110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be8fcd99f62d5547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE8FCD99F62D5547,
        GROUP_NAME,
        "count_rust_a_za_z_xa0_be8fcd99f62d5547"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be8fcd99f62d5547)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be8fcd99f62d5547)]
    fn rust_be8fcd99f62d5547(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be8fcd99f62d5547"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be8fcd99f62d5547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE8FCD99F62D5547,
        GROUP_NAME,
        "count_rust_a_za_z_xa0_be8fcd99f62d5547"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be8fcd99f62d5547)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be8fcd99f62d5547)]
    fn reference_be8fcd99f62d5547(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be8fcd99f62d5547"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9b8cb914703b30a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C9B8CB914703B30A, GROUP_NAME, "count_rust_0_9_c9b8cb914703b30a")]
    #[bench::empty(args = (0usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9b8cb914703b30a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9b8cb914703b30a)]
    fn rust_c9b8cb914703b30a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9b8cb914703b30a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9b8cb914703b30a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9B8CB914703B30A,
        GROUP_NAME,
        "count_rust_0_9_c9b8cb914703b30a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9b8cb914703b30a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9b8cb914703b30a)]
    fn reference_c9b8cb914703b30a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9b8cb914703b30a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d54c46d2641f8cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D54C46D2641F8CB6,
        GROUP_NAME,
        "count_rust_u0000_u001f_u007f_u009f_d54c46d2641f8cb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d54c46d2641f8cb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d54c46d2641f8cb6)]
    fn rust_d54c46d2641f8cb6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d54c46d2641f8cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d54c46d2641f8cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D54C46D2641F8CB6,
        GROUP_NAME,
        "count_rust_u0000_u001f_u007f_u009f_d54c46d2641f8cb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d54c46d2641f8cb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d54c46d2641f8cb6)]
    fn reference_d54c46d2641f8cb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d54c46d2641f8cb6"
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
                criterion::BenchmarkId::new(RUST_5BF96404913FA3F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bf96404913fa3f2(regime);
                    bencher.iter(|| rust_5bf96404913fa3f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BF96404913FA3F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bf96404913fa3f2(regime);
                    bencher.iter(|| reference_5bf96404913fa3f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6064C96F06939EDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6064c96f06939edb(regime);
                    bencher.iter(|| native_6064c96f06939edb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6064C96F06939EDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6064c96f06939edb(regime);
                    bencher.iter(|| rust_6064c96f06939edb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6064C96F06939EDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6064c96f06939edb(regime);
                    bencher.iter(|| reference_6064c96f06939edb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6334C01B19A3E909.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6334c01b19a3e909(regime);
                    bencher.iter(|| rust_6334c01b19a3e909(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6334C01B19A3E909.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6334c01b19a3e909(regime);
                    bencher.iter(|| reference_6334c01b19a3e909(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6698CE3999E515E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6698ce3999e515e7(regime);
                    bencher.iter(|| rust_6698ce3999e515e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6698CE3999E515E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6698ce3999e515e7(regime);
                    bencher.iter(|| reference_6698ce3999e515e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76E7AD5A704E5C3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76e7ad5a704e5c3c(regime);
                    bencher.iter(|| rust_76e7ad5a704e5c3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76E7AD5A704E5C3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76e7ad5a704e5c3c(regime);
                    bencher.iter(|| reference_76e7ad5a704e5c3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76F4F49711536997.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76f4f49711536997(regime);
                    bencher.iter(|| rust_76f4f49711536997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76F4F49711536997.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76f4f49711536997(regime);
                    bencher.iter(|| reference_76f4f49711536997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79D85432D26EA6BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79d85432d26ea6bf(regime);
                    bencher.iter(|| rust_79d85432d26ea6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79D85432D26EA6BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79d85432d26ea6bf(regime);
                    bencher.iter(|| reference_79d85432d26ea6bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B25916DF3AE2698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b25916df3ae2698(regime);
                    bencher.iter(|| native_7b25916df3ae2698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B25916DF3AE2698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b25916df3ae2698(regime);
                    bencher.iter(|| rust_7b25916df3ae2698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B25916DF3AE2698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b25916df3ae2698(regime);
                    bencher.iter(|| reference_7b25916df3ae2698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E00B7BD8FDA6050.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e00b7bd8fda6050(regime);
                    bencher.iter(|| rust_7e00b7bd8fda6050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E00B7BD8FDA6050.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e00b7bd8fda6050(regime);
                    bencher.iter(|| reference_7e00b7bd8fda6050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8099DE44BFF49EAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8099de44bff49eaa(regime);
                    bencher.iter(|| rust_8099de44bff49eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8099DE44BFF49EAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8099de44bff49eaa(regime);
                    bencher.iter(|| reference_8099de44bff49eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_813E0F44A40E4FBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_813e0f44a40e4fba(regime);
                    bencher.iter(|| native_813e0f44a40e4fba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_813E0F44A40E4FBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_813e0f44a40e4fba(regime);
                    bencher.iter(|| rust_813e0f44a40e4fba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_813E0F44A40E4FBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_813e0f44a40e4fba(regime);
                    bencher.iter(|| reference_813e0f44a40e4fba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84B97C634770955F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84b97c634770955f(regime);
                    bencher.iter(|| native_84b97c634770955f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84B97C634770955F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84b97c634770955f(regime);
                    bencher.iter(|| rust_84b97c634770955f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84B97C634770955F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84b97c634770955f(regime);
                    bencher.iter(|| reference_84b97c634770955f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8841AD4E96257643.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8841ad4e96257643(regime);
                    bencher.iter(|| rust_8841ad4e96257643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8841AD4E96257643.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8841ad4e96257643(regime);
                    bencher.iter(|| reference_8841ad4e96257643(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A1009309917E816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a1009309917e816(regime);
                    bencher.iter(|| rust_8a1009309917e816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A1009309917E816.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a1009309917e816(regime);
                    bencher.iter(|| reference_8a1009309917e816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B7ACF22437A5E67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b7acf22437a5e67(regime);
                    bencher.iter(|| rust_8b7acf22437a5e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B7ACF22437A5E67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b7acf22437a5e67(regime);
                    bencher.iter(|| reference_8b7acf22437a5e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D76B9DC54690AAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d76b9dc54690aaa(regime);
                    bencher.iter(|| native_8d76b9dc54690aaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D76B9DC54690AAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d76b9dc54690aaa(regime);
                    bencher.iter(|| rust_8d76b9dc54690aaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D76B9DC54690AAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d76b9dc54690aaa(regime);
                    bencher.iter(|| reference_8d76b9dc54690aaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E01C5F38B027F94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e01c5f38b027f94(regime);
                    bencher.iter(|| native_8e01c5f38b027f94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E01C5F38B027F94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e01c5f38b027f94(regime);
                    bencher.iter(|| rust_8e01c5f38b027f94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E01C5F38B027F94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e01c5f38b027f94(regime);
                    bencher.iter(|| reference_8e01c5f38b027f94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8ED9E7F7CB3E30E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ed9e7f7cb3e30e1(regime);
                    bencher.iter(|| native_8ed9e7f7cb3e30e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8ED9E7F7CB3E30E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ed9e7f7cb3e30e1(regime);
                    bencher.iter(|| rust_8ed9e7f7cb3e30e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8ED9E7F7CB3E30E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ed9e7f7cb3e30e1(regime);
                    bencher.iter(|| reference_8ed9e7f7cb3e30e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91F3C866FFBBFDC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91f3c866ffbbfdc8(regime);
                    bencher.iter(|| rust_91f3c866ffbbfdc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91F3C866FFBBFDC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91f3c866ffbbfdc8(regime);
                    bencher.iter(|| reference_91f3c866ffbbfdc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95B7D6496F98B6BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95b7d6496f98b6be(regime);
                    bencher.iter(|| rust_95b7d6496f98b6be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95B7D6496F98B6BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95b7d6496f98b6be(regime);
                    bencher.iter(|| reference_95b7d6496f98b6be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C722A0B560CE3FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c722a0b560ce3fb(regime);
                    bencher.iter(|| rust_9c722a0b560ce3fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C722A0B560CE3FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c722a0b560ce3fb(regime);
                    bencher.iter(|| reference_9c722a0b560ce3fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A55ECFB08660CE18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a55ecfb08660ce18(regime);
                    bencher.iter(|| rust_a55ecfb08660ce18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A55ECFB08660CE18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a55ecfb08660ce18(regime);
                    bencher.iter(|| reference_a55ecfb08660ce18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A648125C47D3856F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a648125c47d3856f(regime);
                    bencher.iter(|| rust_a648125c47d3856f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A648125C47D3856F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a648125c47d3856f(regime);
                    bencher.iter(|| reference_a648125c47d3856f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF8F5751DD6CEFB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af8f5751dd6cefb6(regime);
                    bencher.iter(|| rust_af8f5751dd6cefb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF8F5751DD6CEFB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af8f5751dd6cefb6(regime);
                    bencher.iter(|| reference_af8f5751dd6cefb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B13D7F3716A97141.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b13d7f3716a97141(regime);
                    bencher.iter(|| rust_b13d7f3716a97141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B13D7F3716A97141.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b13d7f3716a97141(regime);
                    bencher.iter(|| reference_b13d7f3716a97141(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9A0EC6473D31351.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9a0ec6473d31351(regime);
                    bencher.iter(|| rust_b9a0ec6473d31351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9A0EC6473D31351.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9a0ec6473d31351(regime);
                    bencher.iter(|| reference_b9a0ec6473d31351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA61188D09F0A31F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba61188d09f0a31f(regime);
                    bencher.iter(|| rust_ba61188d09f0a31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA61188D09F0A31F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba61188d09f0a31f(regime);
                    bencher.iter(|| reference_ba61188d09f0a31f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BABFCAB2BF392197.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_babfcab2bf392197(regime);
                    bencher.iter(|| rust_babfcab2bf392197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BABFCAB2BF392197.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_babfcab2bf392197(regime);
                    bencher.iter(|| reference_babfcab2bf392197(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD36F3195DAA5110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd36f3195daa5110(regime);
                    bencher.iter(|| rust_bd36f3195daa5110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD36F3195DAA5110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd36f3195daa5110(regime);
                    bencher.iter(|| reference_bd36f3195daa5110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE8FCD99F62D5547.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be8fcd99f62d5547(regime);
                    bencher.iter(|| rust_be8fcd99f62d5547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE8FCD99F62D5547.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be8fcd99f62d5547(regime);
                    bencher.iter(|| reference_be8fcd99f62d5547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9B8CB914703B30A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9b8cb914703b30a(regime);
                    bencher.iter(|| rust_c9b8cb914703b30a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9B8CB914703B30A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9b8cb914703b30a(regime);
                    bencher.iter(|| reference_c9b8cb914703b30a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D54C46D2641F8CB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d54c46d2641f8cb6(regime);
                    bencher.iter(|| rust_d54c46d2641f8cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D54C46D2641F8CB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d54c46d2641f8cb6(regime);
                    bencher.iter(|| reference_d54c46d2641f8cb6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5BF96404913FA3F2 , REFERENCE_5BF96404913FA3F2 , NATIVE_6064C96F06939EDB , RUST_6064C96F06939EDB , REFERENCE_6064C96F06939EDB , RUST_6334C01B19A3E909 , REFERENCE_6334C01B19A3E909 , RUST_6698CE3999E515E7 , REFERENCE_6698CE3999E515E7 , RUST_76E7AD5A704E5C3C , REFERENCE_76E7AD5A704E5C3C , RUST_76F4F49711536997 , REFERENCE_76F4F49711536997 , RUST_79D85432D26EA6BF , REFERENCE_79D85432D26EA6BF , NATIVE_7B25916DF3AE2698 , RUST_7B25916DF3AE2698 , REFERENCE_7B25916DF3AE2698 , RUST_7E00B7BD8FDA6050 , REFERENCE_7E00B7BD8FDA6050 , RUST_8099DE44BFF49EAA , REFERENCE_8099DE44BFF49EAA , NATIVE_813E0F44A40E4FBA , RUST_813E0F44A40E4FBA , REFERENCE_813E0F44A40E4FBA , NATIVE_84B97C634770955F , RUST_84B97C634770955F , REFERENCE_84B97C634770955F , RUST_8841AD4E96257643 , REFERENCE_8841AD4E96257643 , RUST_8A1009309917E816 , REFERENCE_8A1009309917E816 , RUST_8B7ACF22437A5E67 , REFERENCE_8B7ACF22437A5E67 , NATIVE_8D76B9DC54690AAA , RUST_8D76B9DC54690AAA , REFERENCE_8D76B9DC54690AAA , NATIVE_8E01C5F38B027F94 , RUST_8E01C5F38B027F94 , REFERENCE_8E01C5F38B027F94 , NATIVE_8ED9E7F7CB3E30E1 , RUST_8ED9E7F7CB3E30E1 , REFERENCE_8ED9E7F7CB3E30E1 , RUST_91F3C866FFBBFDC8 , REFERENCE_91F3C866FFBBFDC8 , RUST_95B7D6496F98B6BE , REFERENCE_95B7D6496F98B6BE , RUST_9C722A0B560CE3FB , REFERENCE_9C722A0B560CE3FB , RUST_A55ECFB08660CE18 , REFERENCE_A55ECFB08660CE18 , RUST_A648125C47D3856F , REFERENCE_A648125C47D3856F , RUST_AF8F5751DD6CEFB6 , REFERENCE_AF8F5751DD6CEFB6 , RUST_B13D7F3716A97141 , REFERENCE_B13D7F3716A97141 , RUST_B9A0EC6473D31351 , REFERENCE_B9A0EC6473D31351 , RUST_BA61188D09F0A31F , REFERENCE_BA61188D09F0A31F , RUST_BABFCAB2BF392197 , REFERENCE_BABFCAB2BF392197 , RUST_BD36F3195DAA5110 , REFERENCE_BD36F3195DAA5110 , RUST_BE8FCD99F62D5547 , REFERENCE_BE8FCD99F62D5547 , RUST_C9B8CB914703B30A , REFERENCE_C9B8CB914703B30A , RUST_D54C46D2641F8CB6 , REFERENCE_D54C46D2641F8CB6] , } , } ,);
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
