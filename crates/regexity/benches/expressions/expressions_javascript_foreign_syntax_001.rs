//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_foreign_syntax_001";
regexity::regex!(Native0, "[^.[\\]]+|\\[([^.[\\]]*)]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "[^\\w\\d-_]", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "[|\\\\{}()[\\]^$+*?.]", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\\${", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\/\\*[^]*?\\*\\/", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\\0(.)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\0.*", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\0[0-9]+\\0", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\[([^[\\]()]+(?:\\([^)]+\\))?)\\]",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\[([^[]+)\\]\\((.*)\\)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\\[([^[]+)\\]\\(([^)]*)\\)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\\\([*?[\\]{}()!+@|])", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\s+[.[]\\s*|\\s*[.[]\\s+", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^((?:\\0.|[^?#\\0])*)(\\?(?:\\0.|[^#\\0])*)?(#.*)?$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^((?:\\0.|[^?\\0])*)(\\?.*)?$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^(?:[([{<~!]|\\+\\+?|--?)$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^(?:dep:|browser-external:|virtual:)|\\0",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^([^.][^{}[\\]]*)?(\\{[^}]+\\})?(\\[[^\\]]+\\])?$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^[([/+`-]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "^[([/`+-]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "^[([\\-+/`]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "^[-[(/+`]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^[^\"\\\\\\0-\\x1F\\x7F]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "^[^.[]*", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^[^.[]*\\.?", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "^[^\\r\\n\\t ,\\][{}:#\"']", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^[^\\r\\n\\t ?:,\\][{}#&*!|>'\"%@`\\-]",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^[fn]*\\s*([a-z_0-9]+)?\\s*\\(([\\s\\S]*?)\\)\\s*[\\-\\>]*\\s*([a-z_0-9]+(?:<[\\s\\S]+?>)?)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "^\\0", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "^\\0[0-9]+\\0", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^\\0asm", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "{(\\s*):then\\s+$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5887usize,
        id: "a7bd89d955ebe3f3",
        pattern: "[^.[\\]]+|\\[([^.[\\]]*)]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/formDataToJSON.js",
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
            "regex parse error:\n    [^.[\\]]+|\\[([^.[\\]]*)]\n    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 6022usize,
        id: "2204f0e2231dbbf0",
        pattern: "[^\\w\\d-_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/uiModeTestListView.tsx",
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
            "regex parse error:\n    [^\\w\\d-_]\n        ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 6223usize,
        id: "a3f87ffe51c4084a",
        pattern: "[|\\\\{}()[\\]^$+*?.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/client/android.ts",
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
            "regex parse error:\n    [|\\\\{}()[\\]^$+*?.]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 6347usize,
        id: "b1642f1a08976402",
        pattern: "\\${",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/codegen/javascript.ts",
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
            "regex parse error:\n    \\${\n      ^\nerror: unclosed counted repetition",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 6855usize,
        id: "bfc264199ca5e1ee",
        pattern: "\\/\\*[^]*?\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-haste-map/src/lib/dependencyExtractor.ts",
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
            "regex parse error:\n    \\/\\*[^]*?\\*\\/\n        ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 6907usize,
        id: "689d45506b219ed2",
        pattern: "\\0(.)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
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
            "regex parse error:\n    \\0(.)\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 6908usize,
        id: "569a073c3674dbc5",
        pattern: "\\0.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/store/cafs/src/parseTarball.ts",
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
            "regex parse error:\n    \\0.*\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 6914usize,
        id: "01f32a546548916c",
        pattern: "\\0[0-9]+\\0",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/treeUtils.ts",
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
            "regex parse error:\n    \\0[0-9]+\\0\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7347usize,
        id: "b65b0e3d0bc8fbd6",
        pattern: "\\[([^[\\]()]+(?:\\([^)]+\\))?)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/create-manifest.ts",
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
            "regex parse error:\n    \\[([^[\\]()]+(?:\\([^)]+\\))?)\\]\n       ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7348usize,
        id: "dd3635f28ea57466",
        pattern: "\\[([^[]+)\\]\\((.*)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/runtime.ts",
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
            "regex parse error:\n    \\[([^[]+)\\]\\((.*)\\)\n         ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7349usize,
        id: "891ec9e8e7d09487",
        pattern: "\\[([^[]+)\\]\\(([^)]*)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
            "regex parse error:\n    \\[([^[]+)\\]\\(([^)]*)\\)\n         ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7477usize,
        id: "5162562f8ad3190e",
        pattern: "\\\\([*?[\\]{}()!+@|])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/config.ts",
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
            "regex parse error:\n    \\\\([*?[\\]{}()!+@|])\n       ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 8316usize,
        id: "a97e8784976af47d",
        pattern: "\\s+[.[]\\s*|\\s*[.[]\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
            "regex parse error:\n    \\s+[.[]\\s*|\\s*[.[]\\s+\n                    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 8776usize,
        id: "1a29776322b3d4d7",
        pattern: "^((?:\\0.|[^?#\\0])*)(\\?(?:\\0.|[^#\\0])*)?(#.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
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
            "regex parse error:\n    ^((?:\\0.|[^?#\\0])*)(\\?(?:\\0.|[^#\\0])*)?(#.*)?$\n         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 8777usize,
        id: "0a62b52c30660938",
        pattern: "^((?:\\0.|[^?\\0])*)(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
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
            "regex parse error:\n    ^((?:\\0.|[^?\\0])*)(\\?.*)?$\n         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9129usize,
        id: "b2e15900a0c8147c",
        pattern: "^(?:[([{<~!]|\\+\\+?|--?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/keyword-spacing.js",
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
            "regex parse error:\n    ^(?:[([{<~!]|\\+\\+?|--?)$\n        ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 9256usize,
        id: "7e7edd2f029e84d9",
        pattern: "^(?:dep:|browser-external:|virtual:)|\\0",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/sourcemap.ts",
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
            "regex parse error:\n    ^(?:dep:|browser-external:|virtual:)|\\0\n                                         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 9774usize,
        id: "82221df9eab51ef7",
        pattern: "^([^.][^{}[\\]]*)?(\\{[^}]+\\})?(\\[[^\\]]+\\])?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/workspace/projects-filter/src/parseProjectSelector.ts",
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
            "regex parse error:\n    ^([^.][^{}[\\]]*)?(\\{[^}]+\\})?(\\[[^\\]]+\\])?$\n          ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 10955usize,
        id: "a5c07216128cac11",
        pattern: "^[([/+`-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-else-return.js",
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
            "regex parse error:\n    ^[([/+`-]\n     ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 10956usize,
        id: "fbe4dd2930236457",
        pattern: "^[([/`+-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/arrow-body-style.js",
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
            "regex parse error:\n    ^[([/`+-]\n     ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 10957usize,
        id: "916364d6b99cb041",
        pattern: "^[([\\-+/`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unused-labels.js",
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
            "regex parse error:\n    ^[([\\-+/`]\n     ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 10998usize,
        id: "7b2df92a026728eb",
        pattern: "^[-[(/+`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-console.js",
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
            "regex parse error:\n    ^[-[(/+`]\n     ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 11324usize,
        id: "7ef5dfa9c7450f6e",
        pattern: "^[^\"\\\\\\0-\\x1F\\x7F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
            "regex parse error:\n    ^[^\"\\\\\\0-\\x1F\\x7F]\n          ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 11341usize,
        id: "1c15ea745d2cd1c0",
        pattern: "^[^.[]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/config/get.ts",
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
            "regex parse error:\n    ^[^.[]*\n        ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 11342usize,
        id: "aaeb11e4491abec3",
        pattern: "^[^.[]*\\.?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/config/set.ts",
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
            "regex parse error:\n    ^[^.[]*\\.?\n        ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 11389usize,
        id: "6c4d38d5eb16d2c3",
        pattern: "^[^\\r\\n\\t ,\\][{}:#\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
            "regex parse error:\n    ^[^\\r\\n\\t ,\\][{}:#\"']\n     ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 11391usize,
        id: "3c3c2c7b0ab98e55",
        pattern: "^[^\\r\\n\\t ?:,\\][{}#&*!|>'\"%@`\\-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
            "regex parse error:\n    ^[^\\r\\n\\t ?:,\\][{}#&*!|>'\"%@`\\-]\n     ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 11673usize,
        id: "bd605932a1aca241",
        pattern: "^[fn]*\\s*([a-z_0-9]+)?\\s*\\(([\\s\\S]*?)\\)\\s*[\\-\\>]*\\s*([a-z_0-9]+(?:<[\\s\\S]+?>)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgpu/nodes/WGSLNodeFunction.js",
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
            "regex parse error:\n    ^[fn]*\\s*([a-z_0-9]+)?\\s*\\(([\\s\\S]*?)\\)\\s*[\\-\\>]*\\s*([a-z_0-9]+(?:<[\\s\\S]+?>)?)\n                                                 ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 11852usize,
        id: "c3753c1a1308b175",
        pattern: "^\\0",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/nativeConfigCompat.ts",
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
            "regex parse error:\n    ^\\0\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 11853usize,
        id: "3b29f456374ac848",
        pattern: "^\\0[0-9]+\\0",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/treeUtils.ts",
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
            "regex parse error:\n    ^\\0[0-9]+\\0\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 11854usize,
        id: "369a14e96e50aeb0",
        pattern: "^\\0asm",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/ModuleParseError.js",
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
            "regex parse error:\n    ^\\0asm\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 13941usize,
        id: "0616e56585bd3b31",
        pattern: "{(\\s*):then\\s+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/2-analyze/visitors/AwaitBlock.js",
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
            "regex parse error:\n    {(\\s*):then\\s+$\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_a7bd89d955ebe3f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7BD89D955EBE3F3,
        GROUP_NAME,
        "count_javascript_pattern_a7bd89d955ebe3f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7bd89d955ebe3f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7bd89d955ebe3f3)]
    fn native_a7bd89d955ebe3f3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7bd89d955ebe3f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2204f0e2231dbbf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2204F0E2231DBBF0,
        GROUP_NAME,
        "count_javascript_w_d_2204f0e2231dbbf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2204f0e2231dbbf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2204f0e2231dbbf0)]
    fn native_2204f0e2231dbbf0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2204f0e2231dbbf0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3f87ffe51c4084a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3F87FFE51C4084A,
        GROUP_NAME,
        "count_javascript_pattern_a3f87ffe51c4084a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3f87ffe51c4084a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3f87ffe51c4084a)]
    fn native_a3f87ffe51c4084a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3f87ffe51c4084a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1642f1a08976402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1642F1A08976402,
        GROUP_NAME,
        "count_javascript_pattern_b1642f1a08976402"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1642f1a08976402)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1642f1a08976402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1642f1a08976402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1642f1a08976402)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1642f1a08976402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1642f1a08976402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1642f1a08976402)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1642f1a08976402)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1642f1a08976402)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1642f1a08976402)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1642f1a08976402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1642f1a08976402)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1642f1a08976402)]
    fn native_b1642f1a08976402(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1642f1a08976402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfc264199ca5e1ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFC264199CA5E1EE,
        GROUP_NAME,
        "count_javascript_pattern_bfc264199ca5e1ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfc264199ca5e1ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfc264199ca5e1ee)]
    fn native_bfc264199ca5e1ee(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfc264199ca5e1ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_689d45506b219ed2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_689D45506B219ED2,
        GROUP_NAME,
        "count_javascript_0_689d45506b219ed2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_689d45506b219ed2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_689d45506b219ed2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_689d45506b219ed2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_689d45506b219ed2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_689d45506b219ed2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_689d45506b219ed2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_689d45506b219ed2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_689d45506b219ed2)]
    #[bench::space_run(args = (8usize), setup = setup_native_689d45506b219ed2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_689d45506b219ed2)]
    #[bench::alternating(args = (10usize), setup = setup_native_689d45506b219ed2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_689d45506b219ed2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_689d45506b219ed2)]
    fn native_689d45506b219ed2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_689d45506b219ed2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_569a073c3674dbc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_569A073C3674DBC5,
        GROUP_NAME,
        "count_javascript_0_569a073c3674dbc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_569a073c3674dbc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_569a073c3674dbc5)]
    fn native_569a073c3674dbc5(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_569a073c3674dbc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01f32a546548916c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01F32A546548916C,
        GROUP_NAME,
        "count_javascript_0_0_9_0_01f32a546548916c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01f32a546548916c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01f32a546548916c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01f32a546548916c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01f32a546548916c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01f32a546548916c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01f32a546548916c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01f32a546548916c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01f32a546548916c)]
    #[bench::space_run(args = (8usize), setup = setup_native_01f32a546548916c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01f32a546548916c)]
    #[bench::alternating(args = (10usize), setup = setup_native_01f32a546548916c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01f32a546548916c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01f32a546548916c)]
    fn native_01f32a546548916c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01f32a546548916c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b65b0e3d0bc8fbd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B65B0E3D0BC8FBD6,
        GROUP_NAME,
        "count_javascript_pattern_b65b0e3d0bc8fbd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b65b0e3d0bc8fbd6)]
    fn native_b65b0e3d0bc8fbd6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b65b0e3d0bc8fbd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd3635f28ea57466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD3635F28EA57466,
        GROUP_NAME,
        "count_javascript_pattern_dd3635f28ea57466"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd3635f28ea57466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd3635f28ea57466)]
    fn native_dd3635f28ea57466(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd3635f28ea57466"
        );
        std::hint::black_box(result)
    }
    fn setup_native_891ec9e8e7d09487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_891EC9E8E7D09487,
        GROUP_NAME,
        "count_javascript_pattern_891ec9e8e7d09487"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::zero_run(args = (7usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::space_run(args = (8usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::newline_run(args = (9usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::alternating(args = (10usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_891ec9e8e7d09487)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_891ec9e8e7d09487)]
    fn native_891ec9e8e7d09487(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_891ec9e8e7d09487"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5162562f8ad3190e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5162562F8AD3190E,
        GROUP_NAME,
        "count_javascript_pattern_5162562f8ad3190e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5162562f8ad3190e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5162562f8ad3190e)]
    fn native_5162562f8ad3190e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5162562f8ad3190e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a97e8784976af47d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A97E8784976AF47D,
        GROUP_NAME,
        "count_javascript_s_s_s_s_a97e8784976af47d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a97e8784976af47d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a97e8784976af47d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a97e8784976af47d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a97e8784976af47d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a97e8784976af47d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a97e8784976af47d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a97e8784976af47d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a97e8784976af47d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a97e8784976af47d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a97e8784976af47d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a97e8784976af47d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a97e8784976af47d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a97e8784976af47d)]
    fn native_a97e8784976af47d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a97e8784976af47d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a29776322b3d4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A29776322B3D4D7,
        GROUP_NAME,
        "count_javascript_0_0_0_0_1a29776322b3d4d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a29776322b3d4d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a29776322b3d4d7)]
    fn native_1a29776322b3d4d7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a29776322b3d4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a62b52c30660938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A62B52C30660938,
        GROUP_NAME,
        "count_javascript_0_0_0a62b52c30660938"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a62b52c30660938)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a62b52c30660938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a62b52c30660938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a62b52c30660938)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a62b52c30660938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a62b52c30660938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a62b52c30660938)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a62b52c30660938)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a62b52c30660938)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a62b52c30660938)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a62b52c30660938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a62b52c30660938)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a62b52c30660938)]
    fn native_0a62b52c30660938(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a62b52c30660938"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2e15900a0c8147c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2E15900A0C8147C,
        GROUP_NAME,
        "count_javascript_pattern_b2e15900a0c8147c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2e15900a0c8147c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2e15900a0c8147c)]
    fn native_b2e15900a0c8147c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2e15900a0c8147c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e7edd2f029e84d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E7EDD2F029E84D9,
        GROUP_NAME,
        "count_javascript_dep_browser_external_virtual_7e7edd2f029e84d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e7edd2f029e84d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e7edd2f029e84d9)]
    fn native_7e7edd2f029e84d9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e7edd2f029e84d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82221df9eab51ef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82221DF9EAB51EF7,
        GROUP_NAME,
        "count_javascript_pattern_82221df9eab51ef7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::space_run(args = (8usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::alternating(args = (10usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82221df9eab51ef7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82221df9eab51ef7)]
    fn native_82221df9eab51ef7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82221df9eab51ef7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5c07216128cac11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5C07216128CAC11,
        GROUP_NAME,
        "count_javascript_pattern_a5c07216128cac11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5c07216128cac11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5c07216128cac11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5c07216128cac11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5c07216128cac11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5c07216128cac11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5c07216128cac11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5c07216128cac11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5c07216128cac11)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5c07216128cac11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5c07216128cac11)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5c07216128cac11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5c07216128cac11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5c07216128cac11)]
    fn native_a5c07216128cac11(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5c07216128cac11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbe4dd2930236457(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBE4DD2930236457,
        GROUP_NAME,
        "count_javascript_pattern_fbe4dd2930236457"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbe4dd2930236457)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbe4dd2930236457)]
    fn native_fbe4dd2930236457(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbe4dd2930236457"
        );
        std::hint::black_box(result)
    }
    fn setup_native_916364d6b99cb041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_916364D6B99CB041,
        GROUP_NAME,
        "count_javascript_pattern_916364d6b99cb041"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_916364d6b99cb041)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_916364d6b99cb041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_916364d6b99cb041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_916364d6b99cb041)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_916364d6b99cb041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_916364d6b99cb041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_916364d6b99cb041)]
    #[bench::zero_run(args = (7usize), setup = setup_native_916364d6b99cb041)]
    #[bench::space_run(args = (8usize), setup = setup_native_916364d6b99cb041)]
    #[bench::newline_run(args = (9usize), setup = setup_native_916364d6b99cb041)]
    #[bench::alternating(args = (10usize), setup = setup_native_916364d6b99cb041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_916364d6b99cb041)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_916364d6b99cb041)]
    fn native_916364d6b99cb041(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_916364d6b99cb041"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b2df92a026728eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B2DF92A026728EB,
        GROUP_NAME,
        "count_javascript_pattern_7b2df92a026728eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b2df92a026728eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b2df92a026728eb)]
    fn native_7b2df92a026728eb(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b2df92a026728eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ef5dfa9c7450f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EF5DFA9C7450F6E,
        GROUP_NAME,
        "count_javascript_0_x1f_x7f_7ef5dfa9c7450f6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ef5dfa9c7450f6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ef5dfa9c7450f6e)]
    fn native_7ef5dfa9c7450f6e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ef5dfa9c7450f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c15ea745d2cd1c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C15EA745D2CD1C0,
        GROUP_NAME,
        "count_javascript_pattern_1c15ea745d2cd1c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c15ea745d2cd1c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c15ea745d2cd1c0)]
    fn native_1c15ea745d2cd1c0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c15ea745d2cd1c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aaeb11e4491abec3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAEB11E4491ABEC3,
        GROUP_NAME,
        "count_javascript_pattern_aaeb11e4491abec3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::space_run(args = (8usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::alternating(args = (10usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aaeb11e4491abec3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aaeb11e4491abec3)]
    fn native_aaeb11e4491abec3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aaeb11e4491abec3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c4d38d5eb16d2c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C4D38D5EB16D2C3,
        GROUP_NAME,
        "count_javascript_r_n_t_6c4d38d5eb16d2c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c4d38d5eb16d2c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c4d38d5eb16d2c3)]
    fn native_6c4d38d5eb16d2c3(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c4d38d5eb16d2c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c3c2c7b0ab98e55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C3C2C7B0AB98E55,
        GROUP_NAME,
        "count_javascript_r_n_t_3c3c2c7b0ab98e55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c3c2c7b0ab98e55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c3c2c7b0ab98e55)]
    fn native_3c3c2c7b0ab98e55(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c3c2c7b0ab98e55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd605932a1aca241(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD605932A1ACA241,
        GROUP_NAME,
        "count_javascript_fn_s_a_z_bd605932a1aca241"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd605932a1aca241)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd605932a1aca241)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd605932a1aca241)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd605932a1aca241)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd605932a1aca241)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd605932a1aca241)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd605932a1aca241)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd605932a1aca241)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd605932a1aca241)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd605932a1aca241)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd605932a1aca241)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd605932a1aca241)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd605932a1aca241)]
    fn native_bd605932a1aca241(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd605932a1aca241"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3753c1a1308b175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3753C1A1308B175,
        GROUP_NAME,
        "count_javascript_0_c3753c1a1308b175"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3753c1a1308b175)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3753c1a1308b175)]
    fn native_c3753c1a1308b175(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3753c1a1308b175"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b29f456374ac848(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B29F456374AC848,
        GROUP_NAME,
        "count_javascript_0_0_9_0_3b29f456374ac848"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b29f456374ac848)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b29f456374ac848)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b29f456374ac848)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b29f456374ac848)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b29f456374ac848)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b29f456374ac848)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b29f456374ac848)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b29f456374ac848)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b29f456374ac848)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b29f456374ac848)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b29f456374ac848)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b29f456374ac848)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b29f456374ac848)]
    fn native_3b29f456374ac848(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b29f456374ac848"
        );
        std::hint::black_box(result)
    }
    fn setup_native_369a14e96e50aeb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_369A14E96E50AEB0,
        GROUP_NAME,
        "count_javascript_0asm_369a14e96e50aeb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_369a14e96e50aeb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_369a14e96e50aeb0)]
    fn native_369a14e96e50aeb0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_369a14e96e50aeb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0616e56585bd3b31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0616E56585BD3B31,
        GROUP_NAME,
        "count_javascript_s_then_s_0616e56585bd3b31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::space_run(args = (8usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::alternating(args = (10usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0616e56585bd3b31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0616e56585bd3b31)]
    fn native_0616e56585bd3b31(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0616e56585bd3b31"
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
                criterion::BenchmarkId::new(NATIVE_A7BD89D955EBE3F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7bd89d955ebe3f3(regime);
                    bencher.iter(|| native_a7bd89d955ebe3f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2204F0E2231DBBF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2204f0e2231dbbf0(regime);
                    bencher.iter(|| native_2204f0e2231dbbf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3F87FFE51C4084A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3f87ffe51c4084a(regime);
                    bencher.iter(|| native_a3f87ffe51c4084a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1642F1A08976402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1642f1a08976402(regime);
                    bencher.iter(|| native_b1642f1a08976402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFC264199CA5E1EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfc264199ca5e1ee(regime);
                    bencher.iter(|| native_bfc264199ca5e1ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_689D45506B219ED2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_689d45506b219ed2(regime);
                    bencher.iter(|| native_689d45506b219ed2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_569A073C3674DBC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_569a073c3674dbc5(regime);
                    bencher.iter(|| native_569a073c3674dbc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01F32A546548916C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01f32a546548916c(regime);
                    bencher.iter(|| native_01f32a546548916c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B65B0E3D0BC8FBD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b65b0e3d0bc8fbd6(regime);
                    bencher.iter(|| native_b65b0e3d0bc8fbd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD3635F28EA57466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd3635f28ea57466(regime);
                    bencher.iter(|| native_dd3635f28ea57466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_891EC9E8E7D09487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_891ec9e8e7d09487(regime);
                    bencher.iter(|| native_891ec9e8e7d09487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5162562F8AD3190E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5162562f8ad3190e(regime);
                    bencher.iter(|| native_5162562f8ad3190e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A97E8784976AF47D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a97e8784976af47d(regime);
                    bencher.iter(|| native_a97e8784976af47d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A29776322B3D4D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a29776322b3d4d7(regime);
                    bencher.iter(|| native_1a29776322b3d4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A62B52C30660938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a62b52c30660938(regime);
                    bencher.iter(|| native_0a62b52c30660938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2E15900A0C8147C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2e15900a0c8147c(regime);
                    bencher.iter(|| native_b2e15900a0c8147c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E7EDD2F029E84D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e7edd2f029e84d9(regime);
                    bencher.iter(|| native_7e7edd2f029e84d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82221DF9EAB51EF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82221df9eab51ef7(regime);
                    bencher.iter(|| native_82221df9eab51ef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5C07216128CAC11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5c07216128cac11(regime);
                    bencher.iter(|| native_a5c07216128cac11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBE4DD2930236457.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbe4dd2930236457(regime);
                    bencher.iter(|| native_fbe4dd2930236457(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_916364D6B99CB041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_916364d6b99cb041(regime);
                    bencher.iter(|| native_916364d6b99cb041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B2DF92A026728EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b2df92a026728eb(regime);
                    bencher.iter(|| native_7b2df92a026728eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EF5DFA9C7450F6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ef5dfa9c7450f6e(regime);
                    bencher.iter(|| native_7ef5dfa9c7450f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C15EA745D2CD1C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c15ea745d2cd1c0(regime);
                    bencher.iter(|| native_1c15ea745d2cd1c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAEB11E4491ABEC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aaeb11e4491abec3(regime);
                    bencher.iter(|| native_aaeb11e4491abec3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C4D38D5EB16D2C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c4d38d5eb16d2c3(regime);
                    bencher.iter(|| native_6c4d38d5eb16d2c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C3C2C7B0AB98E55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c3c2c7b0ab98e55(regime);
                    bencher.iter(|| native_3c3c2c7b0ab98e55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD605932A1ACA241.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd605932a1aca241(regime);
                    bencher.iter(|| native_bd605932a1aca241(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3753C1A1308B175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3753c1a1308b175(regime);
                    bencher.iter(|| native_c3753c1a1308b175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B29F456374AC848.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b29f456374ac848(regime);
                    bencher.iter(|| native_3b29f456374ac848(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_369A14E96E50AEB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_369a14e96e50aeb0(regime);
                    bencher.iter(|| native_369a14e96e50aeb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0616E56585BD3B31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0616e56585bd3b31(regime);
                    bencher.iter(|| native_0616e56585bd3b31(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A7BD89D955EBE3F3 , NATIVE_2204F0E2231DBBF0 , NATIVE_A3F87FFE51C4084A , NATIVE_B1642F1A08976402 , NATIVE_BFC264199CA5E1EE , NATIVE_689D45506B219ED2 , NATIVE_569A073C3674DBC5 , NATIVE_01F32A546548916C , NATIVE_B65B0E3D0BC8FBD6 , NATIVE_DD3635F28EA57466 , NATIVE_891EC9E8E7D09487 , NATIVE_5162562F8AD3190E , NATIVE_A97E8784976AF47D , NATIVE_1A29776322B3D4D7 , NATIVE_0A62B52C30660938 , NATIVE_B2E15900A0C8147C , NATIVE_7E7EDD2F029E84D9 , NATIVE_82221DF9EAB51EF7 , NATIVE_A5C07216128CAC11 , NATIVE_FBE4DD2930236457 , NATIVE_916364D6B99CB041 , NATIVE_7B2DF92A026728EB , NATIVE_7EF5DFA9C7450F6E , NATIVE_1C15EA745D2CD1C0 , NATIVE_AAEB11E4491ABEC3 , NATIVE_6C4D38D5EB16D2C3 , NATIVE_3C3C2C7B0AB98E55 , NATIVE_BD605932A1ACA241 , NATIVE_C3753C1A1308B175 , NATIVE_3B29F456374AC848 , NATIVE_369A14E96E50AEB0 , NATIVE_0616E56585BD3B31] , } , } ,);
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
