//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_backreference_000";
regexity::regex!(
    Native0,
    " integrity=([\"']?)__WEBPACK_HTML_INTEGRITY__([0-9a-f]+)__([a-z]+)__END__\\1",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    " integrity=(\\\\?[\"']|)__WEBPACK_HTML_INTEGRITY__[0-9a-f]+__[a-z]+__END__\\1",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "([\"'])(?:(?!\\1)[^\\\\]|\\\\.)*\\1",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(['\"])(.*)\\1", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(\\*\\*)((?:.|[\\n])*?)\\1", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(`*)([^`]+)\\1", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(`+)((?:.|[\\n])*?)\\1", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "<!--[^]*?-->|<script\\s+(?:[^>]*|(?:[^=>'\"/]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)\\s+)*)lang=([\"'])?([^\"' >]+)\\1[^>]*>",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "<link(?![\\w-])[^>]*?\\srel=(['\"])modulepreload\\1[^>]*>",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "[^.[\\]]+|\\[(?:(-?\\d+(?:\\.\\d+)?)|([\"'])((?:(?!\\2)[^\\\\]|\\\\.)*?)\\2)\\]|(?=(?:\\.|\\[\\])(?:\\.|\\[\\]|$))",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\.|\\[(?:[^[\\]]*|([\"'])(?:(?!\\1)[^\\\\]|\\\\.)*?\\1)\\]",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\[\\s*(?<attribute>[a-zA-Z_-][a-zA-Z0-9_-]*)\\s*((?<operator>[*|~^$]?=)\\s*(?<quote>['\"])?\\s*(?<value>.*?)\\4\\s*(?<sensitivity>[is])?\\s*)?\\]",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "\\[\\s*(?<attribute>\\w+)\\s*=\\s*(?<quote>\"|')(?<value>\\\\.|.*?(?=\\k<quote>))\\k<quote>\\s*\\]",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<quote>[\"'])(?<value>.*?)\\k<quote>$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^(?<quote>[\"']).*\\k<quote>$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^(?=( +|\\t+))\\1(?:\\t| )", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^(?=(\\t*))\\1(?=( +))\\2\\t",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^([\"'])([\\s\\S]*)\\1$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^(['\"`])([\\s\\S]*)\\1$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^<([a-z][^\\/\\0>:\\x20\\t\\r\\n\\f]*)[\\x20\\t\\r\\n\\f]*\\/?>(?:<\\/\\1>|)$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^https:\\/\\/npm\\.fontawesome\\.com\\/(?:@[^/]+)\\/([^/]+)\\/-\\/([^/]+)\\/\\1-\\2.tgz(?:#|$)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^https?:\\/\\/[^/]+\\/(?:[^/]+\\/)*(?:@.+(?:\\/|(?:%2f)))?([^/]+)\\/(?:-|download)\\/\\1-[^/]+\\.tgz(?:#|$)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^https?:\\/\\/[^/]+\\/.*\\/(@[^/]+)\\/([^/]+)\\/-\\/\\1\\/\\2-(?:[.\\d\\w-]+)\\.tgz(?:#|$)",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "by @[\\w-]+|by \\[@([\\w-]+)\\]\\(https:\\/\\/github\\.com\\/\\1\\)",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
static ENTRIES: [support::Entry; 24usize] = [
    support::Entry {
        local: 0usize,
        index: 234usize,
        id: "77d60cd85dddfe73",
        pattern: " integrity=([\"']?)__WEBPACK_HTML_INTEGRITY__([0-9a-f]+)__([a-z]+)__END__\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
            "regex parse error:\n     integrity=([\"']?)__WEBPACK_HTML_INTEGRITY__([0-9a-f]+)__([a-z]+)__END__\\1\n                                                                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 235usize,
        id: "bd62c723ffc8e7bb",
        pattern: " integrity=(\\\\?[\"']|)__WEBPACK_HTML_INTEGRITY__[0-9a-f]+__[a-z]+__END__\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
            "regex parse error:\n     integrity=(\\\\?[\"']|)__WEBPACK_HTML_INTEGRITY__[0-9a-f]+__[a-z]+__END__\\1\n                                                                           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 2281usize,
        id: "c9dbc6010c081276",
        pattern: "([\"'])(?:(?!\\1)[^\\\\]|\\\\.)*\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/misc.js",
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
            "regex parse error:\n    ([\"'])(?:(?!\\1)[^\\\\]|\\\\.)*\\1\n             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 2284usize,
        id: "0be0f11be6e961cf",
        pattern: "(['\"])(.*)\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/split.ts",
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
            "regex parse error:\n    (['\"])(.*)\\1\n              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 2602usize,
        id: "e3881555488b9f3f",
        pattern: "(\\*\\*)((?:.|[\\n])*?)\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/formatUtils.ts",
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
            "regex parse error:\n    (\\*\\*)((?:.|[\\n])*?)\\1\n                        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 2986usize,
        id: "f673a52fe58d2df5",
        pattern: "(`*)([^`]+)\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/update-rule-type-headers.js",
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
            "regex parse error:\n    (`*)([^`]+)\\1\n               ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 2987usize,
        id: "31af2987cfc6a064",
        pattern: "(`+)((?:.|[\\n])*?)\\1",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/formatUtils.ts",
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
            "regex parse error:\n    (`+)((?:.|[\\n])*?)\\1\n                      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 4211usize,
        id: "9d8a3fb0701e24b4",
        pattern: "<!--[^]*?-->|<script\\s+(?:[^>]*|(?:[^=>'\"/]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)\\s+)*)lang=([\"'])?([^\"' >]+)\\1[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/index.js",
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
            "regex parse error:\n    <!--[^]*?-->|<script\\s+(?:[^>]*|(?:[^=>'\"/]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)\\s+)*)lang=([\"'])?([^\"' >]+)\\1[^>]*>\n                                                                                                        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 4414usize,
        id: "46e82d93a3627124",
        pattern: "<link(?![\\w-])[^>]*?\\srel=(['\"])modulepreload\\1[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/plugin-legacy/src/index.ts",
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
            "regex parse error:\n    <link(?![\\w-])[^>]*?\\srel=(['\"])modulepreload\\1[^>]*>\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 5886usize,
        id: "66eb9d02ffb57726",
        pattern: "[^.[\\]]+|\\[(?:(-?\\d+(?:\\.\\d+)?)|([\"'])((?:(?!\\2)[^\\\\]|\\\\.)*?)\\2)\\]|(?=(?:\\.|\\[\\])(?:\\.|\\[\\]|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
            "regex parse error:\n    [^.[\\]]+|\\[(?:(-?\\d+(?:\\.\\d+)?)|([\"'])((?:(?!\\2)[^\\\\]|\\\\.)*?)\\2)\\]|(?=(?:\\.|\\[\\])(?:\\.|\\[\\]|$))\n                                                 ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 6797usize,
        id: "86115bd8c2619b4d",
        pattern: "\\.|\\[(?:[^[\\]]*|([\"'])(?:(?!\\1)[^\\\\]|\\\\.)*?\\1)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
            "regex parse error:\n    \\.|\\[(?:[^[\\]]*|([\"'])(?:(?!\\1)[^\\\\]|\\\\.)*?\\1)\\]\n                                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7425usize,
        id: "4b7da00f413212af",
        pattern: "\\[\\s*(?<attribute>[a-zA-Z_-][a-zA-Z0-9_-]*)\\s*((?<operator>[*|~^$]?=)\\s*(?<quote>['\"])?\\s*(?<value>.*?)\\4\\s*(?<sensitivity>[is])?\\s*)?\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/attribute-selector-parser.bench.ts",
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
            "regex parse error:\n    \\[\\s*(?<attribute>[a-zA-Z_-][a-zA-Z0-9_-]*)\\s*((?<operator>[*|~^$]?=)\\s*(?<quote>['\"])?\\s*(?<value>.*?)\\4\\s*(?<sensitivity>[is])?\\s*)?\\]\n                                                                                                           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7426usize,
        id: "3da635da113eb7ec",
        pattern: "\\[\\s*(?<attribute>\\w+)\\s*=\\s*(?<quote>\"|')(?<value>\\\\.|.*?(?=\\k<quote>))\\k<quote>\\s*\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/common/AriaQueryHandler.ts",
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
            "regex parse error:\n    \\[\\s*(?<attribute>\\w+)\\s*=\\s*(?<quote>\"|')(?<value>\\\\.|.*?(?=\\k<quote>))\\k<quote>\\s*\\]\n                                                              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 9373usize,
        id: "816d54c1123bfcd7",
        pattern: "^(?<quote>[\"'])(?<value>.*?)\\k<quote>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/massage-ast/index.js",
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
            "regex parse error:\n    ^(?<quote>[\"'])(?<value>.*?)\\k<quote>$\n                                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 9374usize,
        id: "b4001b4ad7605c05",
        pattern: "^(?<quote>[\"']).*\\k<quote>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/print-string.js",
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
            "regex parse error:\n    ^(?<quote>[\"']).*\\k<quote>$\n                     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9461usize,
        id: "a0e6e09d4722f698",
        pattern: "^(?=( +|\\t+))\\1(?:\\t| )",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-mixed-spaces-and-tabs.js",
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
            "regex parse error:\n    ^(?=( +|\\t+))\\1(?:\\t| )\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 9462usize,
        id: "df590b70a6edeb49",
        pattern: "^(?=(\\t*))\\1(?=( +))\\2\\t",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-mixed-spaces-and-tabs.js",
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
            "regex parse error:\n    ^(?=(\\t*))\\1(?=( +))\\2\\t\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 9616usize,
        id: "7275547a0544c7d7",
        pattern: "^([\"'])([\\s\\S]*)\\1$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    ^([\"'])([\\s\\S]*)\\1$\n                    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 9619usize,
        id: "e7f365aa69e819e3",
        pattern: "^(['\"`])([\\s\\S]*)\\1$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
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
            "regex parse error:\n    ^(['\"`])([\\s\\S]*)\\1$\n                     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 10573usize,
        id: "98c796f3a98e844f",
        pattern: "^<([a-z][^\\/\\0>:\\x20\\t\\r\\n\\f]*)[\\x20\\t\\r\\n\\f]*\\/?>(?:<\\/\\1>|)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/core/var/rsingleTag.js",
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
            "regex parse error:\n    ^<([a-z][^\\/\\0>:\\x20\\t\\r\\n\\f]*)[\\x20\\t\\r\\n\\f]*\\/?>(?:<\\/\\1>|)$\n                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 12621usize,
        id: "192b695886a3432c",
        pattern: "^https:\\/\\/npm\\.fontawesome\\.com\\/(?:@[^/]+)\\/([^/]+)\\/-\\/([^/]+)\\/\\1-\\2.tgz(?:#|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
            "regex parse error:\n    ^https:\\/\\/npm\\.fontawesome\\.com\\/(?:@[^/]+)\\/([^/]+)\\/-\\/([^/]+)\\/\\1-\\2.tgz(?:#|$)\n                                                                       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 12662usize,
        id: "26c9924592589527",
        pattern: "^https?:\\/\\/[^/]+\\/(?:[^/]+\\/)*(?:@.+(?:\\/|(?:%2f)))?([^/]+)\\/(?:-|download)\\/\\1-[^/]+\\.tgz(?:#|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
            "regex parse error:\n    ^https?:\\/\\/[^/]+\\/(?:[^/]+\\/)*(?:@.+(?:\\/|(?:%2f)))?([^/]+)\\/(?:-|download)\\/\\1-[^/]+\\.tgz(?:#|$)\n                                                                                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 12663usize,
        id: "c54e320741932093",
        pattern: "^https?:\\/\\/[^/]+\\/.*\\/(@[^/]+)\\/([^/]+)\\/-\\/\\1\\/\\2-(?:[.\\d\\w-]+)\\.tgz(?:#|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
            "regex parse error:\n    ^https?:\\/\\/[^/]+\\/.*\\/(@[^/]+)\\/([^/]+)\\/-\\/\\1\\/\\2-(?:[.\\d\\w-]+)\\.tgz(?:#|$)\n                                                 ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 13125usize,
        id: "5edf6b165a2a439a",
        pattern: "by @[\\w-]+|by \\[@([\\w-]+)\\]\\(https:\\/\\/github\\.com\\/\\1\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/lint-changelog.js",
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
            "regex parse error:\n    by @[\\w-]+|by \\[@([\\w-]+)\\]\\(https:\\/\\/github\\.com\\/\\1\\)\n                                                        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_77d60cd85dddfe73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77D60CD85DDDFE73,
        GROUP_NAME,
        "count_javascript_integrity_webpack_html_integ_77d60cd85dddfe73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::space_run(args = (8usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::alternating(args = (10usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77d60cd85dddfe73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77d60cd85dddfe73)]
    fn native_77d60cd85dddfe73(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77d60cd85dddfe73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd62c723ffc8e7bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD62C723FFC8E7BB,
        GROUP_NAME,
        "count_javascript_integrity_webpack_html_integ_bd62c723ffc8e7bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd62c723ffc8e7bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd62c723ffc8e7bb)]
    fn native_bd62c723ffc8e7bb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd62c723ffc8e7bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9dbc6010c081276(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9DBC6010C081276,
        GROUP_NAME,
        "count_javascript_1_1_c9dbc6010c081276"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9dbc6010c081276)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9dbc6010c081276)]
    fn native_c9dbc6010c081276(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9dbc6010c081276"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0be0f11be6e961cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BE0F11BE6E961CF,
        GROUP_NAME,
        "count_javascript_1_0be0f11be6e961cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0be0f11be6e961cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0be0f11be6e961cf)]
    fn native_0be0f11be6e961cf(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0be0f11be6e961cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3881555488b9f3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3881555488B9F3F,
        GROUP_NAME,
        "count_javascript_n_1_e3881555488b9f3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3881555488b9f3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3881555488b9f3f)]
    fn native_e3881555488b9f3f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3881555488b9f3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f673a52fe58d2df5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F673A52FE58D2DF5,
        GROUP_NAME,
        "count_javascript_1_f673a52fe58d2df5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f673a52fe58d2df5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f673a52fe58d2df5)]
    fn native_f673a52fe58d2df5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f673a52fe58d2df5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31af2987cfc6a064(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31AF2987CFC6A064,
        GROUP_NAME,
        "count_javascript_n_1_31af2987cfc6a064"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::space_run(args = (8usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::alternating(args = (10usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31af2987cfc6a064)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31af2987cfc6a064)]
    fn native_31af2987cfc6a064(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31af2987cfc6a064"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d8a3fb0701e24b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D8A3FB0701E24B4,
        GROUP_NAME,
        "count_javascript_script_s_s_s_9d8a3fb0701e24b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d8a3fb0701e24b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d8a3fb0701e24b4)]
    fn native_9d8a3fb0701e24b4(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d8a3fb0701e24b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46e82d93a3627124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46E82D93A3627124,
        GROUP_NAME,
        "count_javascript_link_w_srel_modulepreload_46e82d93a3627124"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46e82d93a3627124)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46e82d93a3627124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46e82d93a3627124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46e82d93a3627124)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46e82d93a3627124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46e82d93a3627124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46e82d93a3627124)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46e82d93a3627124)]
    #[bench::space_run(args = (8usize), setup = setup_native_46e82d93a3627124)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46e82d93a3627124)]
    #[bench::alternating(args = (10usize), setup = setup_native_46e82d93a3627124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46e82d93a3627124)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46e82d93a3627124)]
    fn native_46e82d93a3627124(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46e82d93a3627124"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66eb9d02ffb57726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66EB9D02FFB57726,
        GROUP_NAME,
        "count_javascript_d_d_2_2_66eb9d02ffb57726"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::space_run(args = (8usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::alternating(args = (10usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66eb9d02ffb57726)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66eb9d02ffb57726)]
    fn native_66eb9d02ffb57726(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66eb9d02ffb57726"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86115bd8c2619b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86115BD8C2619B4D,
        GROUP_NAME,
        "count_javascript_1_1_86115bd8c2619b4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86115bd8c2619b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86115bd8c2619b4d)]
    fn native_86115bd8c2619b4d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86115bd8c2619b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b7da00f413212af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B7DA00F413212AF,
        GROUP_NAME,
        "count_javascript_s_attribute_a_za_4b7da00f413212af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b7da00f413212af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b7da00f413212af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b7da00f413212af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b7da00f413212af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b7da00f413212af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b7da00f413212af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b7da00f413212af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b7da00f413212af)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b7da00f413212af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b7da00f413212af)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b7da00f413212af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b7da00f413212af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b7da00f413212af)]
    fn native_4b7da00f413212af(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b7da00f413212af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3da635da113eb7ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DA635DA113EB7EC,
        GROUP_NAME,
        "count_javascript_s_attribute_w_s_3da635da113eb7ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3da635da113eb7ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3da635da113eb7ec)]
    fn native_3da635da113eb7ec(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3da635da113eb7ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_816d54c1123bfcd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_816D54C1123BFCD7,
        GROUP_NAME,
        "count_javascript_quote_value_k_quote_816d54c1123bfcd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_816d54c1123bfcd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_816d54c1123bfcd7)]
    fn native_816d54c1123bfcd7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_816d54c1123bfcd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4001b4ad7605c05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4001B4AD7605C05,
        GROUP_NAME,
        "count_javascript_quote_k_quote_b4001b4ad7605c05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4001b4ad7605c05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4001b4ad7605c05)]
    fn native_b4001b4ad7605c05(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4001b4ad7605c05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0e6e09d4722f698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0E6E09D4722F698,
        GROUP_NAME,
        "count_javascript_t_1_t_a0e6e09d4722f698"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0e6e09d4722f698)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0e6e09d4722f698)]
    fn native_a0e6e09d4722f698(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0e6e09d4722f698"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df590b70a6edeb49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF590B70A6EDEB49,
        GROUP_NAME,
        "count_javascript_t_1_2_t_df590b70a6edeb49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::space_run(args = (8usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::alternating(args = (10usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df590b70a6edeb49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df590b70a6edeb49)]
    fn native_df590b70a6edeb49(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df590b70a6edeb49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7275547a0544c7d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7275547A0544C7D7,
        GROUP_NAME,
        "count_javascript_s_s_1_7275547a0544c7d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7275547a0544c7d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7275547a0544c7d7)]
    fn native_7275547a0544c7d7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7275547a0544c7d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7f365aa69e819e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7F365AA69E819E3,
        GROUP_NAME,
        "count_javascript_s_s_1_e7f365aa69e819e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7f365aa69e819e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7f365aa69e819e3)]
    fn native_e7f365aa69e819e3(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7f365aa69e819e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98c796f3a98e844f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98C796F3A98E844F,
        GROUP_NAME,
        "count_javascript_a_z_0_x20_98c796f3a98e844f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::space_run(args = (8usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::alternating(args = (10usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98c796f3a98e844f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98c796f3a98e844f)]
    fn native_98c796f3a98e844f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98c796f3a98e844f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_192b695886a3432c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_192B695886A3432C,
        GROUP_NAME,
        "count_javascript_https_npm_fontawesome_com_192b695886a3432c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_192b695886a3432c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_192b695886a3432c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_192b695886a3432c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_192b695886a3432c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_192b695886a3432c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_192b695886a3432c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_192b695886a3432c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_192b695886a3432c)]
    #[bench::space_run(args = (8usize), setup = setup_native_192b695886a3432c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_192b695886a3432c)]
    #[bench::alternating(args = (10usize), setup = setup_native_192b695886a3432c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_192b695886a3432c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_192b695886a3432c)]
    fn native_192b695886a3432c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_192b695886a3432c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26c9924592589527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26C9924592589527,
        GROUP_NAME,
        "count_javascript_https_2f_download_1_26c9924592589527"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26c9924592589527)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26c9924592589527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26c9924592589527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26c9924592589527)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26c9924592589527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26c9924592589527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26c9924592589527)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26c9924592589527)]
    #[bench::space_run(args = (8usize), setup = setup_native_26c9924592589527)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26c9924592589527)]
    #[bench::alternating(args = (10usize), setup = setup_native_26c9924592589527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26c9924592589527)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26c9924592589527)]
    fn native_26c9924592589527(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26c9924592589527"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c54e320741932093(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C54E320741932093,
        GROUP_NAME,
        "count_javascript_https_1_2_d_c54e320741932093"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c54e320741932093)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c54e320741932093)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c54e320741932093)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c54e320741932093)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c54e320741932093)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c54e320741932093)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c54e320741932093)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c54e320741932093)]
    #[bench::space_run(args = (8usize), setup = setup_native_c54e320741932093)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c54e320741932093)]
    #[bench::alternating(args = (10usize), setup = setup_native_c54e320741932093)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c54e320741932093)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c54e320741932093)]
    fn native_c54e320741932093(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c54e320741932093"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5edf6b165a2a439a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EDF6B165A2A439A,
        GROUP_NAME,
        "count_javascript_by_w_by_w_5edf6b165a2a439a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::space_run(args = (8usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::alternating(args = (10usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5edf6b165a2a439a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5edf6b165a2a439a)]
    fn native_5edf6b165a2a439a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5edf6b165a2a439a"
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
                criterion::BenchmarkId::new(NATIVE_77D60CD85DDDFE73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77d60cd85dddfe73(regime);
                    bencher.iter(|| native_77d60cd85dddfe73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD62C723FFC8E7BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd62c723ffc8e7bb(regime);
                    bencher.iter(|| native_bd62c723ffc8e7bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9DBC6010C081276.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9dbc6010c081276(regime);
                    bencher.iter(|| native_c9dbc6010c081276(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BE0F11BE6E961CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0be0f11be6e961cf(regime);
                    bencher.iter(|| native_0be0f11be6e961cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3881555488B9F3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3881555488b9f3f(regime);
                    bencher.iter(|| native_e3881555488b9f3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F673A52FE58D2DF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f673a52fe58d2df5(regime);
                    bencher.iter(|| native_f673a52fe58d2df5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31AF2987CFC6A064.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31af2987cfc6a064(regime);
                    bencher.iter(|| native_31af2987cfc6a064(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D8A3FB0701E24B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d8a3fb0701e24b4(regime);
                    bencher.iter(|| native_9d8a3fb0701e24b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46E82D93A3627124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46e82d93a3627124(regime);
                    bencher.iter(|| native_46e82d93a3627124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66EB9D02FFB57726.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66eb9d02ffb57726(regime);
                    bencher.iter(|| native_66eb9d02ffb57726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86115BD8C2619B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86115bd8c2619b4d(regime);
                    bencher.iter(|| native_86115bd8c2619b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B7DA00F413212AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b7da00f413212af(regime);
                    bencher.iter(|| native_4b7da00f413212af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DA635DA113EB7EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3da635da113eb7ec(regime);
                    bencher.iter(|| native_3da635da113eb7ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_816D54C1123BFCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_816d54c1123bfcd7(regime);
                    bencher.iter(|| native_816d54c1123bfcd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4001B4AD7605C05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4001b4ad7605c05(regime);
                    bencher.iter(|| native_b4001b4ad7605c05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0E6E09D4722F698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0e6e09d4722f698(regime);
                    bencher.iter(|| native_a0e6e09d4722f698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF590B70A6EDEB49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df590b70a6edeb49(regime);
                    bencher.iter(|| native_df590b70a6edeb49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7275547A0544C7D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7275547a0544c7d7(regime);
                    bencher.iter(|| native_7275547a0544c7d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7F365AA69E819E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7f365aa69e819e3(regime);
                    bencher.iter(|| native_e7f365aa69e819e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98C796F3A98E844F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98c796f3a98e844f(regime);
                    bencher.iter(|| native_98c796f3a98e844f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_192B695886A3432C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_192b695886a3432c(regime);
                    bencher.iter(|| native_192b695886a3432c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26C9924592589527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26c9924592589527(regime);
                    bencher.iter(|| native_26c9924592589527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C54E320741932093.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c54e320741932093(regime);
                    bencher.iter(|| native_c54e320741932093(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EDF6B165A2A439A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5edf6b165a2a439a(regime);
                    bencher.iter(|| native_5edf6b165a2a439a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_77D60CD85DDDFE73 , NATIVE_BD62C723FFC8E7BB , NATIVE_C9DBC6010C081276 , NATIVE_0BE0F11BE6E961CF , NATIVE_E3881555488B9F3F , NATIVE_F673A52FE58D2DF5 , NATIVE_31AF2987CFC6A064 , NATIVE_9D8A3FB0701E24B4 , NATIVE_46E82D93A3627124 , NATIVE_66EB9D02FFB57726 , NATIVE_86115BD8C2619B4D , NATIVE_4B7DA00F413212AF , NATIVE_3DA635DA113EB7EC , NATIVE_816D54C1123BFCD7 , NATIVE_B4001B4AD7605C05 , NATIVE_A0E6E09D4722F698 , NATIVE_DF590B70A6EDEB49 , NATIVE_7275547A0544C7D7 , NATIVE_E7F365AA69E819E3 , NATIVE_98C796F3A98E844F , NATIVE_192B695886A3432C , NATIVE_26C9924592589527 , NATIVE_C54E320741932093 , NATIVE_5EDF6B165A2A439A] , } , } ,);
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
