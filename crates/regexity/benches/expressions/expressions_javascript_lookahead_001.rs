//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_lookahead_001";
regexity::regex!(Native0, "\\.0(?=$|e)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\\/:.*?(?=\\/|$)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\\/\\*((?!\\*\\/)[\\s\\S]*?)\\*\\/",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "\\/\\*\\*(?:[^*]|\\*(?!\\/))*\\*\\/[ \\t]*",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\?(?!.*[/|}])", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\\[(?:fullhash|hash):(?!\\d+\\])\\w",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\\\(?![$()+.?^{}])", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\\\\(?![^!\"#$%&'()*+,\\-./:;<=>?@[\\\\\\]^_`{|}~])",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\\\(?<escaped>[\\\\$}])|\\$\\{(?<variable>[a-zA-Z]\\w*)(?<operator>:-|-|(?=\\}))|(?<unknown>\\$\\{)|\\}",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\\\(?=[\"')])", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\\\\?\\?(?!.*[/|}])", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\blang(?:uage)?-([\\w.]+)(?!\\S)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "\\bimport\\.meta\\.env\\b(?!\\.)",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "\\n(?=[^\\n])", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\r\\n|\\r(?!\\n)|\\n", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^#(?:##(?:[^#]|#(?!##))*(?:###|$)|.*)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^(-[a-z]+-)(?=[a-z])", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^(?!$)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^(?![-?:,\\][{}#&*!|>'\"%@` \\t\\r\\n]).([ \\t]*(?![,\\][{}:# \\t\\r\\n]).)*$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^(?![a-zA-Z]:)[\\w@](?!.*:\\/\\/)",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(?![a-zA-Z]:[\\\\/]|\\\\\\\\|\\.{0,2}(?:\\/|$))((?:@[^/]+\\/)?[^/]+)\\/*(.*|)$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^(?![a-zA-Z]:[\\\\/]|\\\\\\\\|\\.{0,2}(?:\\/|$))((?:node:)?(?:@[^/]+\\/)?[^/]+)\\/*(.*|)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^(?!\\.*\\/|\\.*$|\\w:)(.+)$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^(?!\\.{0,2}(\\/|$))(@[^/]*\\/)?([^/]+)",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^(?!node)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(?!if)([^\"'\\s(]+)(\\s+)\\(",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "^(?!v)[a-z0-9._-]+$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^(?!style[\\s=]|on)[a-z](?:[\\w:-]*\\w)?",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:(?![^:@\\/?#]+:[^:@\\/]*@)(http|https|ws|wss):\\/\\/)?((?:(([^:@\\/?#]*)(?::([^:@\\/?#]*))?)?@)?((?:[a-f0-9]{0,4}:){2,7}[a-f0-9]{0,4}|[^:\\/?#]*)(?::(\\d*))?)(((\\/(?:[^?#](?![^?#\\/]*\\.[^?#\\/.]+(?:[?#]|$)))*\\/?)?([^?#\\/]*))(?:\\?([^#]*))?(?:#(.*))?)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:[^\\\\]|\\\\.)*?\\\\([0-3][0-7]{1,2}|[4-7][0-7]|0(?=[89])|[1-7])",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^(?:\\'\\'\\'(?:[^\\'\\\\]|\\\\[\\s\\S]|\\'{1,2}(?=[^\\']))*(?:\\'\\'\\'|$)|\\\"\\\"\\\"(?:[^\\\"\\\\]|\\\\[\\s\\S]|\\\"{1,2}(?=[^\\\"]))*(?:\\\"\\\"\\\"|$)|\\'(?:[^\\\\\\']|\\\\[\\s\\S])*(?:\\'|$)|\\\"(?:[^\\\\\\\"]|\\\\[\\s\\S])*(?:\\\"|$))",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:\\d*\\.\\d+|\\d+)(?:%|[a-z]+)$|^(?!0+$)\\d+$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6666usize,
        id: "65d159bb26caa225",
        pattern: "\\.0(?=$|e)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/misc.js",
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
            "regex parse error:\n    \\.0(?=$|e)\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 6812usize,
        id: "981cdc102719af0b",
        pattern: "\\/:.*?(?=\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/index.ts",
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
            "regex parse error:\n    \\/:.*?(?=\\/|$)\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 6849usize,
        id: "47e8886304093c45",
        pattern: "\\/\\*((?!\\*\\/)[\\s\\S]*?)\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
            "regex parse error:\n    \\/\\*((?!\\*\\/)[\\s\\S]*?)\\*\\/\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 6857usize,
        id: "41e05eee5bbe5389",
        pattern: "\\/\\*\\*(?:[^*]|\\*(?!\\/))*\\*\\/[ \\t]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
            "regex parse error:\n    \\/\\*\\*(?:[^*]|\\*(?!\\/))*\\*\\/[ \\t]*\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 6930usize,
        id: "5ce1f1eb11490af3",
        pattern: "\\?(?!.*[/|}])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
            "regex parse error:\n    \\?(?!.*[/|}])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7328usize,
        id: "b427a92e48c7d9a1",
        pattern: "\\[(?:fullhash|hash):(?!\\d+\\])\\w",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
            "regex parse error:\n    \\[(?:fullhash|hash):(?!\\d+\\])\\w\n                        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7468usize,
        id: "c72556aaf1661a39",
        pattern: "\\\\(?![$()+.?^{}])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-util/src/replacePathSepForGlob.ts",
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
            "regex parse error:\n    \\\\(?![$()+.?^{}])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7469usize,
        id: "e765d3e0fdfe0112",
        pattern: "\\\\(?![^!\"#$%&'()*+,\\-./:;<=>?@[\\\\\\]^_`{|}~])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
            "regex parse error:\n    \\\\(?![^!\"#$%&'()*+,\\-./:;<=>?@[\\\\\\]^_`{|}~])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7471usize,
        id: "6a8d4c1e6908b0bf",
        pattern: "\\\\(?<escaped>[\\\\$}])|\\$\\{(?<variable>[a-zA-Z]\\w*)(?<operator>:-|-|(?=\\}))|(?<unknown>\\$\\{)|\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/miscUtils.ts",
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
            "regex parse error:\n    \\\\(?<escaped>[\\\\$}])|\\$\\{(?<variable>[a-zA-Z]\\w*)(?<operator>:-|-|(?=\\}))|(?<unknown>\\$\\{)|\\}\n                                                                      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7473usize,
        id: "5b8bacabf93cbdc4",
        pattern: "\\\\(?=[\"')])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/massage-ast/index.js",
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
            "regex parse error:\n    \\\\(?=[\"')])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7503usize,
        id: "78464c4e3e400d66",
        pattern: "\\\\?\\?(?!.*[/|}])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
            "regex parse error:\n    \\\\?\\?(?!.*[/|}])\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7928usize,
        id: "42b28d4f8547d670",
        pattern: "\\blang(?:uage)?-([\\w.]+)(?!\\S)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
            "regex parse error:\n    \\blang(?:uage)?-([\\w.]+)(?!\\S)\n                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7919usize,
        id: "2ccf575bc4b46895",
        pattern: "\\bimport\\.meta\\.env\\b(?!\\.)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/env/vite-plugin-import-meta-env.ts",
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
            "regex parse error:\n    \\bimport\\.meta\\.env\\b(?!\\.)\n                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 8062usize,
        id: "7998376531770838",
        pattern: "\\n(?=[^\\n])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
            "regex parse error:\n    \\n(?=[^\\n])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 8145usize,
        id: "bc4c9b97b62cdbe6",
        pattern: "\\r\\n|\\r(?!\\n)|\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/utils.ts",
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
            "regex parse error:\n    \\r\\n|\\r(?!\\n)|\\n\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 8669usize,
        id: "9da9a3503a869454",
        pattern: "^#(?:##(?:[^#]|#(?!##))*(?:###|$)|.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
            "regex parse error:\n    ^#(?:##(?:[^#]|#(?!##))*(?:###|$)|.*)\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 8834usize,
        id: "e80660fac1d5ff04",
        pattern: "^(-[a-z]+-)(?=[a-z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    ^(-[a-z]+-)(?=[a-z])\n               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 8991usize,
        id: "8211c9f956a372f0",
        pattern: "^(?!$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
            "regex parse error:\n    ^(?!$)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 8994usize,
        id: "3b6c638a17c11c7b",
        pattern: "^(?![-?:,\\][{}#&*!|>'\"%@` \\t\\r\\n]).([ \\t]*(?![,\\][{}:# \\t\\r\\n]).)*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/syml.ts",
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
            "regex parse error:\n    ^(?![-?:,\\][{}#&*!|>'\"%@` \\t\\r\\n]).([ \\t]*(?![,\\][{}:# \\t\\r\\n]).)*$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 8997usize,
        id: "65f8caf284b8573e",
        pattern: "^(?![a-zA-Z]:)[\\w@](?!.*:\\/\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
            "regex parse error:\n    ^(?![a-zA-Z]:)[\\w@](?!.*:\\/\\/)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 8998usize,
        id: "983824bc68951251",
        pattern: "^(?![a-zA-Z]:[\\\\/]|\\\\\\\\|\\.{0,2}(?:\\/|$))((?:@[^/]+\\/)?[^/]+)\\/*(.*|)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-pnp/sources/loader/applyPatch.ts",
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
            "regex parse error:\n    ^(?![a-zA-Z]:[\\\\/]|\\\\\\\\|\\.{0,2}(?:\\/|$))((?:@[^/]+\\/)?[^/]+)\\/*(.*|)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 8999usize,
        id: "adabc6628ec58d04",
        pattern: "^(?![a-zA-Z]:[\\\\/]|\\\\\\\\|\\.{0,2}(?:\\/|$))((?:node:)?(?:@[^/]+\\/)?[^/]+)\\/*(.*|)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
            "regex parse error:\n    ^(?![a-zA-Z]:[\\\\/]|\\\\\\\\|\\.{0,2}(?:\\/|$))((?:node:)?(?:@[^/]+\\/)?[^/]+)\\/*(.*|)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 9001usize,
        id: "f3d743f4418cbaca",
        pattern: "^(?!\\.*\\/|\\.*$|\\w:)(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-config-alias/index.ts",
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
            "regex parse error:\n    ^(?!\\.*\\/|\\.*$|\\w:)(.+)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 9002usize,
        id: "7a96da041ed0122f",
        pattern: "^(?!\\.{0,2}(\\/|$))(@[^/]*\\/)?([^/]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-doctor/sources/cli.ts",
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
            "regex parse error:\n    ^(?!\\.{0,2}(\\/|$))(@[^/]*\\/)?([^/]+)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 9005usize,
        id: "165a656432d504ea",
        pattern: "^(?!node)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/browserslistTargetHandler.js",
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
            "regex parse error:\n    ^(?!node)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 9004usize,
        id: "00afd7975bf7b962",
        pattern: "^(?!if)([^\"'\\s(]+)(\\s+)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
            "regex parse error:\n    ^(?!if)([^\"'\\s(]+)(\\s+)\\(\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9007usize,
        id: "93573387578db097",
        pattern: "^(?!v)[a-z0-9._-]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/Configuration.ts",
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
            "regex parse error:\n    ^(?!v)[a-z0-9._-]+$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 9006usize,
        id: "67c1483845706414",
        pattern: "^(?!style[\\s=]|on)[a-z](?:[\\w:-]*\\w)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
            "regex parse error:\n    ^(?!style[\\s=]|on)[a-z](?:[\\w:-]*\\w)?\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 9015usize,
        id: "c3b3a704c110fbc7",
        pattern: "^(?:(?![^:@\\/?#]+:[^:@\\/]*@)(http|https|ws|wss):\\/\\/)?((?:(([^:@\\/?#]*)(?::([^:@\\/?#]*))?)?@)?((?:[a-f0-9]{0,4}:){2,7}[a-f0-9]{0,4}|[^:\\/?#]*)(?::(\\d*))?)(((\\/(?:[^?#](?![^?#\\/]*\\.[^?#\\/.]+(?:[?#]|$)))*\\/?)?([^?#\\/]*))(?:\\?([^#]*))?(?:#(.*))?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/engine.io-client/lib/contrib/parseuri.ts",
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
            "regex parse error:\n    ^(?:(?![^:@\\/?#]+:[^:@\\/]*@)(http|https|ws|wss):\\/\\/)?((?:(([^:@\\/?#]*)(?::([^:@\\/?#]*))?)?@)?((?:[a-f0-9]{0,4}:){2,7}[a-f0-9]{0,4}|[^:\\/?#]*)(?::(\\d*))?)(((\\/(?:[^?#](?![^?#\\/]*\\.[^?#\\/.]+(?:[?#]|$)))*\\/?)?([^?#\\/]*))(?:\\?([^#]*))?(?:#(.*))?)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 9150usize,
        id: "33f2bd5d92c1454f",
        pattern: "^(?:[^\\\\]|\\\\.)*?\\\\([0-3][0-7]{1,2}|[4-7][0-7]|0(?=[89])|[1-7])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-octal-escape.js",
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
            "regex parse error:\n    ^(?:[^\\\\]|\\\\.)*?\\\\([0-3][0-7]{1,2}|[4-7][0-7]|0(?=[89])|[1-7])\n                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 9168usize,
        id: "62625be9b0a1edbf",
        pattern: "^(?:\\'\\'\\'(?:[^\\'\\\\]|\\\\[\\s\\S]|\\'{1,2}(?=[^\\']))*(?:\\'\\'\\'|$)|\\\"\\\"\\\"(?:[^\\\"\\\\]|\\\\[\\s\\S]|\\\"{1,2}(?=[^\\\"]))*(?:\\\"\\\"\\\"|$)|\\'(?:[^\\\\\\']|\\\\[\\s\\S])*(?:\\'|$)|\\\"(?:[^\\\\\\\"]|\\\\[\\s\\S])*(?:\\\"|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
            "regex parse error:\n    ^(?:\\'\\'\\'(?:[^\\'\\\\]|\\\\[\\s\\S]|\\'{1,2}(?=[^\\']))*(?:\\'\\'\\'|$)|\\\"\\\"\\\"(?:[^\\\"\\\\]|\\\\[\\s\\S]|\\\"{1,2}(?=[^\\\"]))*(?:\\\"\\\"\\\"|$)|\\'(?:[^\\\\\\']|\\\\[\\s\\S])*(?:\\'|$)|\\\"(?:[^\\\\\\\"]|\\\\[\\s\\S])*(?:\\\"|$))\n                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 9214usize,
        id: "3646f4e8e04efc4c",
        pattern: "^(?:\\d*\\.\\d+|\\d+)(?:%|[a-z]+)$|^(?!0+$)\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    ^(?:\\d*\\.\\d+|\\d+)(?:%|[a-z]+)$|^(?!0+$)\\d+$\n                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_65d159bb26caa225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65D159BB26CAA225,
        GROUP_NAME,
        "count_javascript_0_e_65d159bb26caa225"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65d159bb26caa225)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65d159bb26caa225)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65d159bb26caa225)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65d159bb26caa225)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65d159bb26caa225)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65d159bb26caa225)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65d159bb26caa225)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65d159bb26caa225)]
    #[bench::space_run(args = (8usize), setup = setup_native_65d159bb26caa225)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65d159bb26caa225)]
    #[bench::alternating(args = (10usize), setup = setup_native_65d159bb26caa225)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65d159bb26caa225)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65d159bb26caa225)]
    fn native_65d159bb26caa225(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65d159bb26caa225"
        );
        std::hint::black_box(result)
    }
    fn setup_native_981cdc102719af0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_981CDC102719AF0B,
        GROUP_NAME,
        "count_javascript_pattern_981cdc102719af0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_981cdc102719af0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_981cdc102719af0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_981cdc102719af0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_981cdc102719af0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_981cdc102719af0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_981cdc102719af0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_981cdc102719af0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_981cdc102719af0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_981cdc102719af0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_981cdc102719af0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_981cdc102719af0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_981cdc102719af0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_981cdc102719af0b)]
    fn native_981cdc102719af0b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_981cdc102719af0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47e8886304093c45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47E8886304093C45,
        GROUP_NAME,
        "count_javascript_s_s_47e8886304093c45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47e8886304093c45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47e8886304093c45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47e8886304093c45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47e8886304093c45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47e8886304093c45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47e8886304093c45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47e8886304093c45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47e8886304093c45)]
    #[bench::space_run(args = (8usize), setup = setup_native_47e8886304093c45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47e8886304093c45)]
    #[bench::alternating(args = (10usize), setup = setup_native_47e8886304093c45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47e8886304093c45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47e8886304093c45)]
    fn native_47e8886304093c45(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47e8886304093c45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41e05eee5bbe5389(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41E05EEE5BBE5389,
        GROUP_NAME,
        "count_javascript_t_41e05eee5bbe5389"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::space_run(args = (8usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::alternating(args = (10usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41e05eee5bbe5389)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41e05eee5bbe5389)]
    fn native_41e05eee5bbe5389(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41e05eee5bbe5389"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ce1f1eb11490af3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CE1F1EB11490AF3,
        GROUP_NAME,
        "count_javascript_pattern_5ce1f1eb11490af3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ce1f1eb11490af3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ce1f1eb11490af3)]
    fn native_5ce1f1eb11490af3(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ce1f1eb11490af3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b427a92e48c7d9a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B427A92E48C7D9A1,
        GROUP_NAME,
        "count_javascript_fullhash_hash_d_w_b427a92e48c7d9a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b427a92e48c7d9a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b427a92e48c7d9a1)]
    fn native_b427a92e48c7d9a1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b427a92e48c7d9a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c72556aaf1661a39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C72556AAF1661A39,
        GROUP_NAME,
        "count_javascript_pattern_c72556aaf1661a39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::space_run(args = (8usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::alternating(args = (10usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c72556aaf1661a39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c72556aaf1661a39)]
    fn native_c72556aaf1661a39(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c72556aaf1661a39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e765d3e0fdfe0112(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E765D3E0FDFE0112,
        GROUP_NAME,
        "count_javascript_pattern_e765d3e0fdfe0112"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::space_run(args = (8usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::alternating(args = (10usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e765d3e0fdfe0112)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e765d3e0fdfe0112)]
    fn native_e765d3e0fdfe0112(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e765d3e0fdfe0112"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a8d4c1e6908b0bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A8D4C1E6908B0BF,
        GROUP_NAME,
        "count_javascript_escaped_variable_a_za_6a8d4c1e6908b0bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a8d4c1e6908b0bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a8d4c1e6908b0bf)]
    fn native_6a8d4c1e6908b0bf(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a8d4c1e6908b0bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b8bacabf93cbdc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B8BACABF93CBDC4,
        GROUP_NAME,
        "count_javascript_pattern_5b8bacabf93cbdc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b8bacabf93cbdc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b8bacabf93cbdc4)]
    fn native_5b8bacabf93cbdc4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b8bacabf93cbdc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78464c4e3e400d66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78464C4E3E400D66,
        GROUP_NAME,
        "count_javascript_pattern_78464c4e3e400d66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::space_run(args = (8usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::alternating(args = (10usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78464c4e3e400d66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78464c4e3e400d66)]
    fn native_78464c4e3e400d66(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78464c4e3e400d66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42b28d4f8547d670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42B28D4F8547D670,
        GROUP_NAME,
        "count_javascript_blang_uage_w_s_42b28d4f8547d670"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::space_run(args = (8usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::alternating(args = (10usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42b28d4f8547d670)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42b28d4f8547d670)]
    fn native_42b28d4f8547d670(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42b28d4f8547d670"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ccf575bc4b46895(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CCF575BC4B46895,
        GROUP_NAME,
        "count_javascript_bimport_meta_env_b_2ccf575bc4b46895"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ccf575bc4b46895)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ccf575bc4b46895)]
    fn native_2ccf575bc4b46895(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ccf575bc4b46895"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7998376531770838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7998376531770838,
        GROUP_NAME,
        "count_javascript_n_n_7998376531770838"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7998376531770838)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7998376531770838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7998376531770838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7998376531770838)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7998376531770838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7998376531770838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7998376531770838)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7998376531770838)]
    #[bench::space_run(args = (8usize), setup = setup_native_7998376531770838)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7998376531770838)]
    #[bench::alternating(args = (10usize), setup = setup_native_7998376531770838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7998376531770838)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7998376531770838)]
    fn native_7998376531770838(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7998376531770838"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc4c9b97b62cdbe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC4C9B97B62CDBE6,
        GROUP_NAME,
        "count_javascript_r_n_r_n_bc4c9b97b62cdbe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc4c9b97b62cdbe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc4c9b97b62cdbe6)]
    fn native_bc4c9b97b62cdbe6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc4c9b97b62cdbe6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9da9a3503a869454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DA9A3503A869454,
        GROUP_NAME,
        "count_javascript_pattern_9da9a3503a869454"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9da9a3503a869454)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9da9a3503a869454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9da9a3503a869454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9da9a3503a869454)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9da9a3503a869454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9da9a3503a869454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9da9a3503a869454)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9da9a3503a869454)]
    #[bench::space_run(args = (8usize), setup = setup_native_9da9a3503a869454)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9da9a3503a869454)]
    #[bench::alternating(args = (10usize), setup = setup_native_9da9a3503a869454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9da9a3503a869454)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9da9a3503a869454)]
    fn native_9da9a3503a869454(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9da9a3503a869454"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e80660fac1d5ff04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E80660FAC1D5FF04,
        GROUP_NAME,
        "count_javascript_a_z_a_z_e80660fac1d5ff04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::space_run(args = (8usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::alternating(args = (10usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e80660fac1d5ff04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e80660fac1d5ff04)]
    fn native_e80660fac1d5ff04(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e80660fac1d5ff04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8211c9f956a372f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8211C9F956A372F0,
        GROUP_NAME,
        "count_javascript_pattern_8211c9f956a372f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8211c9f956a372f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8211c9f956a372f0)]
    fn native_8211c9f956a372f0(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8211c9f956a372f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b6c638a17c11c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B6C638A17C11C7B,
        GROUP_NAME,
        "count_javascript_t_r_n_t_3b6c638a17c11c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b6c638a17c11c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b6c638a17c11c7b)]
    fn native_3b6c638a17c11c7b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b6c638a17c11c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65f8caf284b8573e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65F8CAF284B8573E,
        GROUP_NAME,
        "count_javascript_a_za_z_w_65f8caf284b8573e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::space_run(args = (8usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::alternating(args = (10usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65f8caf284b8573e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65f8caf284b8573e)]
    fn native_65f8caf284b8573e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65f8caf284b8573e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_983824bc68951251(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_983824BC68951251,
        GROUP_NAME,
        "count_javascript_a_za_z_0_983824bc68951251"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_983824bc68951251)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_983824bc68951251)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_983824bc68951251)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_983824bc68951251)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_983824bc68951251)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_983824bc68951251)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_983824bc68951251)]
    #[bench::zero_run(args = (7usize), setup = setup_native_983824bc68951251)]
    #[bench::space_run(args = (8usize), setup = setup_native_983824bc68951251)]
    #[bench::newline_run(args = (9usize), setup = setup_native_983824bc68951251)]
    #[bench::alternating(args = (10usize), setup = setup_native_983824bc68951251)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_983824bc68951251)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_983824bc68951251)]
    fn native_983824bc68951251(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_983824bc68951251"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adabc6628ec58d04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADABC6628EC58D04,
        GROUP_NAME,
        "count_javascript_a_za_z_0_adabc6628ec58d04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::space_run(args = (8usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::alternating(args = (10usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adabc6628ec58d04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adabc6628ec58d04)]
    fn native_adabc6628ec58d04(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adabc6628ec58d04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3d743f4418cbaca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3D743F4418CBACA,
        GROUP_NAME,
        "count_javascript_w_f3d743f4418cbaca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3d743f4418cbaca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3d743f4418cbaca)]
    fn native_f3d743f4418cbaca(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3d743f4418cbaca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a96da041ed0122f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A96DA041ED0122F,
        GROUP_NAME,
        "count_javascript_0_2_7a96da041ed0122f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a96da041ed0122f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a96da041ed0122f)]
    fn native_7a96da041ed0122f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a96da041ed0122f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_165a656432d504ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_165A656432D504EA,
        GROUP_NAME,
        "count_javascript_node_165a656432d504ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_165a656432d504ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_165a656432d504ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_165a656432d504ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_165a656432d504ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_165a656432d504ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_165a656432d504ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_165a656432d504ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_165a656432d504ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_165a656432d504ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_165a656432d504ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_165a656432d504ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_165a656432d504ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_165a656432d504ea)]
    fn native_165a656432d504ea(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_165a656432d504ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00afd7975bf7b962(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00AFD7975BF7B962,
        GROUP_NAME,
        "count_javascript_if_s_s_00afd7975bf7b962"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::space_run(args = (8usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::alternating(args = (10usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00afd7975bf7b962)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00afd7975bf7b962)]
    fn native_00afd7975bf7b962(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00afd7975bf7b962"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93573387578db097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93573387578DB097,
        GROUP_NAME,
        "count_javascript_v_a_z0_9_93573387578db097"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93573387578db097)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93573387578db097)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93573387578db097)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93573387578db097)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93573387578db097)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93573387578db097)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93573387578db097)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93573387578db097)]
    #[bench::space_run(args = (8usize), setup = setup_native_93573387578db097)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93573387578db097)]
    #[bench::alternating(args = (10usize), setup = setup_native_93573387578db097)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93573387578db097)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93573387578db097)]
    fn native_93573387578db097(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93573387578db097"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67c1483845706414(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67C1483845706414,
        GROUP_NAME,
        "count_javascript_style_s_on_a_67c1483845706414"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67c1483845706414)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67c1483845706414)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67c1483845706414)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67c1483845706414)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67c1483845706414)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67c1483845706414)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67c1483845706414)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67c1483845706414)]
    #[bench::space_run(args = (8usize), setup = setup_native_67c1483845706414)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67c1483845706414)]
    #[bench::alternating(args = (10usize), setup = setup_native_67c1483845706414)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67c1483845706414)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67c1483845706414)]
    fn native_67c1483845706414(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67c1483845706414"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3b3a704c110fbc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3B3A704C110FBC7,
        GROUP_NAME,
        "count_javascript_http_https_ws_wss_c3b3a704c110fbc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3b3a704c110fbc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3b3a704c110fbc7)]
    fn native_c3b3a704c110fbc7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3b3a704c110fbc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33f2bd5d92c1454f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33F2BD5D92C1454F,
        GROUP_NAME,
        "count_javascript_0_3_0_7_33f2bd5d92c1454f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::space_run(args = (8usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::alternating(args = (10usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33f2bd5d92c1454f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33f2bd5d92c1454f)]
    fn native_33f2bd5d92c1454f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33f2bd5d92c1454f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62625be9b0a1edbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62625BE9B0A1EDBF,
        GROUP_NAME,
        "count_javascript_s_s_1_2_62625be9b0a1edbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62625be9b0a1edbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62625be9b0a1edbf)]
    fn native_62625be9b0a1edbf(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62625be9b0a1edbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3646f4e8e04efc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3646F4E8E04EFC4C,
        GROUP_NAME,
        "count_javascript_d_d_d_a_3646f4e8e04efc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3646f4e8e04efc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3646f4e8e04efc4c)]
    fn native_3646f4e8e04efc4c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3646f4e8e04efc4c"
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
                criterion::BenchmarkId::new(NATIVE_65D159BB26CAA225.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65d159bb26caa225(regime);
                    bencher.iter(|| native_65d159bb26caa225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_981CDC102719AF0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_981cdc102719af0b(regime);
                    bencher.iter(|| native_981cdc102719af0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47E8886304093C45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47e8886304093c45(regime);
                    bencher.iter(|| native_47e8886304093c45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41E05EEE5BBE5389.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41e05eee5bbe5389(regime);
                    bencher.iter(|| native_41e05eee5bbe5389(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CE1F1EB11490AF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ce1f1eb11490af3(regime);
                    bencher.iter(|| native_5ce1f1eb11490af3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B427A92E48C7D9A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b427a92e48c7d9a1(regime);
                    bencher.iter(|| native_b427a92e48c7d9a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C72556AAF1661A39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c72556aaf1661a39(regime);
                    bencher.iter(|| native_c72556aaf1661a39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E765D3E0FDFE0112.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e765d3e0fdfe0112(regime);
                    bencher.iter(|| native_e765d3e0fdfe0112(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A8D4C1E6908B0BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a8d4c1e6908b0bf(regime);
                    bencher.iter(|| native_6a8d4c1e6908b0bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B8BACABF93CBDC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b8bacabf93cbdc4(regime);
                    bencher.iter(|| native_5b8bacabf93cbdc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78464C4E3E400D66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78464c4e3e400d66(regime);
                    bencher.iter(|| native_78464c4e3e400d66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42B28D4F8547D670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42b28d4f8547d670(regime);
                    bencher.iter(|| native_42b28d4f8547d670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CCF575BC4B46895.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ccf575bc4b46895(regime);
                    bencher.iter(|| native_2ccf575bc4b46895(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7998376531770838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7998376531770838(regime);
                    bencher.iter(|| native_7998376531770838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC4C9B97B62CDBE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc4c9b97b62cdbe6(regime);
                    bencher.iter(|| native_bc4c9b97b62cdbe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DA9A3503A869454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9da9a3503a869454(regime);
                    bencher.iter(|| native_9da9a3503a869454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E80660FAC1D5FF04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e80660fac1d5ff04(regime);
                    bencher.iter(|| native_e80660fac1d5ff04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8211C9F956A372F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8211c9f956a372f0(regime);
                    bencher.iter(|| native_8211c9f956a372f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B6C638A17C11C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b6c638a17c11c7b(regime);
                    bencher.iter(|| native_3b6c638a17c11c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65F8CAF284B8573E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65f8caf284b8573e(regime);
                    bencher.iter(|| native_65f8caf284b8573e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_983824BC68951251.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_983824bc68951251(regime);
                    bencher.iter(|| native_983824bc68951251(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADABC6628EC58D04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adabc6628ec58d04(regime);
                    bencher.iter(|| native_adabc6628ec58d04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3D743F4418CBACA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3d743f4418cbaca(regime);
                    bencher.iter(|| native_f3d743f4418cbaca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A96DA041ED0122F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a96da041ed0122f(regime);
                    bencher.iter(|| native_7a96da041ed0122f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_165A656432D504EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_165a656432d504ea(regime);
                    bencher.iter(|| native_165a656432d504ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00AFD7975BF7B962.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00afd7975bf7b962(regime);
                    bencher.iter(|| native_00afd7975bf7b962(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93573387578DB097.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93573387578db097(regime);
                    bencher.iter(|| native_93573387578db097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67C1483845706414.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67c1483845706414(regime);
                    bencher.iter(|| native_67c1483845706414(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3B3A704C110FBC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3b3a704c110fbc7(regime);
                    bencher.iter(|| native_c3b3a704c110fbc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33F2BD5D92C1454F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33f2bd5d92c1454f(regime);
                    bencher.iter(|| native_33f2bd5d92c1454f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62625BE9B0A1EDBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62625be9b0a1edbf(regime);
                    bencher.iter(|| native_62625be9b0a1edbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3646F4E8E04EFC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3646f4e8e04efc4c(regime);
                    bencher.iter(|| native_3646f4e8e04efc4c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_65D159BB26CAA225 , NATIVE_981CDC102719AF0B , NATIVE_47E8886304093C45 , NATIVE_41E05EEE5BBE5389 , NATIVE_5CE1F1EB11490AF3 , NATIVE_B427A92E48C7D9A1 , NATIVE_C72556AAF1661A39 , NATIVE_E765D3E0FDFE0112 , NATIVE_6A8D4C1E6908B0BF , NATIVE_5B8BACABF93CBDC4 , NATIVE_78464C4E3E400D66 , NATIVE_42B28D4F8547D670 , NATIVE_2CCF575BC4B46895 , NATIVE_7998376531770838 , NATIVE_BC4C9B97B62CDBE6 , NATIVE_9DA9A3503A869454 , NATIVE_E80660FAC1D5FF04 , NATIVE_8211C9F956A372F0 , NATIVE_3B6C638A17C11C7B , NATIVE_65F8CAF284B8573E , NATIVE_983824BC68951251 , NATIVE_ADABC6628EC58D04 , NATIVE_F3D743F4418CBACA , NATIVE_7A96DA041ED0122F , NATIVE_165A656432D504EA , NATIVE_00AFD7975BF7B962 , NATIVE_93573387578DB097 , NATIVE_67C1483845706414 , NATIVE_C3B3A704C110FBC7 , NATIVE_33F2BD5D92C1454F , NATIVE_62625BE9B0A1EDBF , NATIVE_3646F4E8E04EFC4C] , } , } ,);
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
