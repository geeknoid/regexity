//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_lookahead_000";
regexity::regex!(
    Native0,
    "## (?<code>YN[0-9]{4}) - `(?<name>[A-Z_]+)`\\n\\n(?<details>(?:.(?!##))+)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "## ([\\w]+)\\n\\n([^]+?)(?=$|\\n\\n## )",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "&(?=(?:#\\d{1,7}|#x[\\da-f]{1,6}|[\\da-z]{1,31});)",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(<h3[^>]*>.*?<\\/h3>)\\n\\[source\\]\\(([^)]+)\\)(?! \\[npm package\\])",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(=)\\?(?=&|$)|\\?\\?", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?!^)@.*$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?!^)\\b\\w|\\s+|\\W+", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?!^)_", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?:\\r\\n?|\\n)(?=.*[\\r\\n])",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?:\\s|\\/\\/.*(?!.)|\\/\\*(?:[^*]|\\*(?!\\/))\\*\\/)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?:^|[\\\\/\\s\"'])(?:astro[\\\\/]bin[\\\\/]astro\\.mjs|\\.bin[\\\\/]astro(?:\\.cmd)?)(?=$|[\\s\"'])",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?:^|[^\\p{L}\\p{N}_$.])this(?![\\p{L}\\p{N}_$])",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?:^|\\r?\\n) *(@[^\\n\\r]*?) *\\r?\\n *(?![^\\n\\r@]*\\/\\/[^]*)([^\\s@][^\\n\\r@]+?) *\\r?\\n",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?=<!--)([\\s\\S]*?)-->", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(?=\\.js$)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(\\.\\d+?)0+(?=e|$)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(\\/|(.)?\\\\(?![$()*+.?[\\\\\\]^{|}]))",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(\\w+)(?=baz)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(^|,)\\s*0(?:deg|grad|rad|turn)\\s*(?=,|$)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(^|\\/)(?!\\.\\.)[^/]+\\/\\.\\.\\/",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(^|\\\\+)?(\\\\[A-F0-9]{1,6}) (?![a-fA-F0-9 ])",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(^|\\\\+)?(\\\\[A-F0-9]{1,6})\\x20(?![a-fA-F0-9\\x20])",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(^|\\s)((?:\\d+\\.?\\d*|\\.\\d+))\\s*\\/\\s*1(?=$|\\s)",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(default\\s+as\\s+)([A-Za-z_$][\\w$]*)AstroComponent(?=\\s*\\})",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(even|odd|\\+?(\\d+|\\d*n(\\s*[+-]\\s*\\d+)?)|-\\d*n(\\s*\\+\\s*\\d+))((?=\\s*[,)])|\\s+of(\\s+|(?=[.#[*:&])))",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, ";(?![^(]*\\))", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "<\\/(?=script\\b)", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "<\\/style(?=[\\t\\n\\f\\r />])",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "=(?!\\{)(?:\"(?:\\\\[\\s\\S]|[^\\\\\"])*\"|'(?:\\\\[\\s\\S]|[^\\\\'])*'|[^\\s'\">]+)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "[^.[\\]]+|(?=(?:\\.)(?:\\.|$))",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\.(?=e|$)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\.?(?=[A-Z])", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 303usize,
        id: "b3ba1ff5823cbaf1",
        pattern: "## (?<code>YN[0-9]{4}) - `(?<name>[A-Z_]+)`\\n\\n(?<details>(?:.(?!##))+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/commands/explain.ts",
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
            "regex parse error:\n    ## (?<code>YN[0-9]{4}) - `(?<name>[A-Z_]+)`\\n\\n(?<details>(?:.(?!##))+)\n                                                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 304usize,
        id: "c70191be6c64ba7a",
        pattern: "## ([\\w]+)\\n\\n([^]+?)(?=$|\\n\\n## )",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/process-messages/index.js",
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
            "regex parse error:\n    ## ([\\w]+)\\n\\n([^]+?)(?=$|\\n\\n## )\n                   ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 434usize,
        id: "28285b77dc406f3b",
        pattern: "&(?=(?:#\\d{1,7}|#x[\\da-f]{1,6}|[\\da-z]{1,31});)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
            "regex parse error:\n    &(?=(?:#\\d{1,7}|#x[\\da-f]{1,6}|[\\da-z]{1,31});)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 798usize,
        id: "e309b06f1ead581d",
        pattern: "(<h3[^>]*>.*?<\\/h3>)\\n\\[source\\]\\(([^)]+)\\)(?! \\[npm package\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/main/build-site.js",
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
            "regex parse error:\n    (<h3[^>]*>.*?<\\/h3>)\\n\\[source\\]\\(([^)]+)\\)(?! \\[npm package\\])\n                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 819usize,
        id: "8cf04f2f9dc91da3",
        pattern: "(=)\\?(?=&|$)|\\?\\?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax/jsonp.js",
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
            "regex parse error:\n    (=)\\?(?=&|$)|\\?\\?\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 829usize,
        id: "8fea686432bf6896",
        pattern: "(?!^)@.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/error-message.js",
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
            "regex parse error:\n    (?!^)@.*$\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 830usize,
        id: "6ae808f13d4f3751",
        pattern: "(?!^)\\b\\w|\\s+|\\W+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/util.ts",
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
            "regex parse error:\n    (?!^)\\b\\w|\\s+|\\W+\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 831usize,
        id: "0e2a0c048b0908c7",
        pattern: "(?!^)_",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/index.js",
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
            "regex parse error:\n    (?!^)_\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1007usize,
        id: "b9efcde8d1457659",
        pattern: "(?:\\r\\n?|\\n)(?=.*[\\r\\n])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/ng-schematics/tools/projects.mjs",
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
            "regex parse error:\n    (?:\\r\\n?|\\n)(?=.*[\\r\\n])\n                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1013usize,
        id: "c0513d00df355e87",
        pattern: "(?:\\s|\\/\\/.*(?!.)|\\/\\*(?:[^*]|\\*(?!\\/))\\*\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
            "regex parse error:\n    (?:\\s|\\/\\/.*(?!.)|\\/\\*(?:[^*]|\\*(?!\\/))\\*\\/)\n                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1049usize,
        id: "83eb809b2e32354a",
        pattern: "(?:^|[\\\\/\\s\"'])(?:astro[\\\\/]bin[\\\\/]astro\\.mjs|\\.bin[\\\\/]astro(?:\\.cmd)?)(?=$|[\\s\"'])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/dev/lockfile.ts",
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
            "regex parse error:\n    (?:^|[\\\\/\\s\"'])(?:astro[\\\\/]bin[\\\\/]astro\\.mjs|\\.bin[\\\\/]astro(?:\\.cmd)?)(?=$|[\\s\"'])\n                                                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1057usize,
        id: "c67ee36a476eacc6",
        pattern: "(?:^|[^\\p{L}\\p{N}_$.])this(?![\\p{L}\\p{N}_$])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
            "regex parse error:\n    (?:^|[^\\p{L}\\p{N}_$.])this(?![\\p{L}\\p{N}_$])\n                              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1066usize,
        id: "957a57d9db6b2c2f",
        pattern: "(?:^|\\r?\\n) *(@[^\\n\\r]*?) *\\r?\\n *(?![^\\n\\r@]*\\/\\/[^]*)([^\\s@][^\\n\\r@]+?) *\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
            "regex parse error:\n    (?:^|\\r?\\n) *(@[^\\n\\r]*?) *\\r?\\n *(?![^\\n\\r@]*\\/\\/[^]*)([^\\s@][^\\n\\r@]+?) *\\r?\\n\n                                      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1379usize,
        id: "cf42b29c243d1e35",
        pattern: "(?=<!--)([\\s\\S]*?)-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/html-reporter/bundle.ts",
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
            "regex parse error:\n    (?=<!--)([\\s\\S]*?)-->\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1385usize,
        id: "e5887f77dd3e05a9",
        pattern: "(?=\\.js$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/common/minify.js",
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
            "regex parse error:\n    (?=\\.js$)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 2628usize,
        id: "6f973c374a40087f",
        pattern: "(\\.\\d+?)0+(?=e|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/print-number.js",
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
            "regex parse error:\n    (\\.\\d+?)0+(?=e|$)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 2638usize,
        id: "3e05b51c19f5fb23",
        pattern: "(\\/|(.)?\\\\(?![$()*+.?[\\\\\\]^{|}]))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-regex-util/src/index.ts",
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
            "regex parse error:\n    (\\/|(.)?\\\\(?![$()*+.?[\\\\\\]^{|}]))\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 14007usize,
        id: "90db33848163d97a",
        pattern: "(\\w+)(?=baz)",
        engine: "Rust regress",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbo-esregex/src/lib.rs#L424",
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
            "regex parse error:\n    (\\w+)(?=baz)\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 2934usize,
        id: "35c2579406c4a83f",
        pattern: "(^|,)\\s*0(?:deg|grad|rad|turn)\\s*(?=,|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    (^|,)\\s*0(?:deg|grad|rad|turn)\\s*(?=,|$)\n                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 2956usize,
        id: "f6779b13817b5f9a",
        pattern: "(^|\\/)(?!\\.\\.)[^/]+\\/\\.\\.\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/CleanPlugin.js",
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
            "regex parse error:\n    (^|\\/)(?!\\.\\.)[^/]+\\/\\.\\.\\/\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 2966usize,
        id: "8457a48af677bb3d",
        pattern: "(^|\\\\+)?(\\\\[A-F0-9]{1,6}) (?![a-fA-F0-9 ])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    (^|\\\\+)?(\\\\[A-F0-9]{1,6}) (?![a-fA-F0-9 ])\n                              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 2967usize,
        id: "6b412cbc37a0970f",
        pattern: "(^|\\\\+)?(\\\\[A-F0-9]{1,6})\\x20(?![a-fA-F0-9\\x20])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/transitions/cssesc.ts",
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
            "regex parse error:\n    (^|\\\\+)?(\\\\[A-F0-9]{1,6})\\x20(?![a-fA-F0-9\\x20])\n                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 2972usize,
        id: "78487df1377a6b0b",
        pattern: "(^|\\s)((?:\\d+\\.?\\d*|\\.\\d+))\\s*\\/\\s*1(?=$|\\s)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    (^|\\s)((?:\\d+\\.?\\d*|\\.\\d+))\\s*\\/\\s*1(?=$|\\s)\n                                        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 3041usize,
        id: "8b0b7c9bd7bbadd5",
        pattern: "(default\\s+as\\s+)([A-Za-z_$][\\w$]*)AstroComponent(?=\\s*\\})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/typescript/utils.ts",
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
            "regex parse error:\n    (default\\s+as\\s+)([A-Za-z_$][\\w$]*)AstroComponent(?=\\s*\\})\n                                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 3048usize,
        id: "e0600aa5500e1f79",
        pattern: "(even|odd|\\+?(\\d+|\\d*n(\\s*[+-]\\s*\\d+)?)|-\\d*n(\\s*\\+\\s*\\d+))((?=\\s*[,)])|\\s+of(\\s+|(?=[.#[*:&])))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
            "regex parse error:\n    (even|odd|\\+?(\\d+|\\d*n(\\s*[+-]\\s*\\d+)?)|-\\d*n(\\s*\\+\\s*\\d+))((?=\\s*[,)])|\\s+of(\\s+|(?=[.#[*:&])))\n                                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 4188usize,
        id: "00c2a93fcaaac038",
        pattern: ";(?![^(]*\\))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/normalizeProp.ts",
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
            "regex parse error:\n    ;(?![^(]*\\))\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 4316usize,
        id: "5a6a9dc3770a7bbe",
        pattern: "<\\/(?=script\\b)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/embed/html.js",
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
            "regex parse error:\n    <\\/(?=script\\b)\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 4330usize,
        id: "64a963dfa3588f67",
        pattern: "<\\/style(?=[\\t\\n\\f\\r />])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
            "regex parse error:\n    <\\/style(?=[\\t\\n\\f\\r />])\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 4488usize,
        id: "09d21e286c92fdae",
        pattern: "=(?!\\{)(?:\"(?:\\\\[\\s\\S]|[^\\\\\"])*\"|'(?:\\\\[\\s\\S]|[^\\\\'])*'|[^\\s'\">]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
            "regex parse error:\n    =(?!\\{)(?:\"(?:\\\\[\\s\\S]|[^\\\\\"])*\"|'(?:\\\\[\\s\\S]|[^\\\\'])*'|[^\\s'\">]+)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 5885usize,
        id: "80179e187c12343f",
        pattern: "[^.[\\]]+|(?=(?:\\.)(?:\\.|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/expect-utils/src/utils.ts",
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
            "regex parse error:\n    [^.[\\]]+|(?=(?:\\.)(?:\\.|$))\n    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 6623usize,
        id: "ba9f6278491db9f7",
        pattern: "\\.(?=e|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/print-number.js",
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
            "regex parse error:\n    \\.(?=e|$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 6668usize,
        id: "2b5385906eff7b3d",
        pattern: "\\.?(?=[A-Z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/events/error.ts",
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
            "regex parse error:\n    \\.?(?=[A-Z])\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_b3ba1ff5823cbaf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3BA1FF5823CBAF1,
        GROUP_NAME,
        "count_javascript_code_yn_0_9_b3ba1ff5823cbaf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3ba1ff5823cbaf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3ba1ff5823cbaf1)]
    fn native_b3ba1ff5823cbaf1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3ba1ff5823cbaf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c70191be6c64ba7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C70191BE6C64BA7A,
        GROUP_NAME,
        "count_javascript_w_n_n_n_c70191be6c64ba7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c70191be6c64ba7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c70191be6c64ba7a)]
    fn native_c70191be6c64ba7a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c70191be6c64ba7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28285b77dc406f3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28285B77DC406F3B,
        GROUP_NAME,
        "count_javascript_d_1_7_x_28285b77dc406f3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28285b77dc406f3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28285b77dc406f3b)]
    fn native_28285b77dc406f3b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28285b77dc406f3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e309b06f1ead581d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E309B06F1EAD581D,
        GROUP_NAME,
        "count_javascript_h3_h3_n_source_e309b06f1ead581d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e309b06f1ead581d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e309b06f1ead581d)]
    fn native_e309b06f1ead581d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e309b06f1ead581d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cf04f2f9dc91da3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CF04F2F9DC91DA3,
        GROUP_NAME,
        "count_javascript_pattern_8cf04f2f9dc91da3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cf04f2f9dc91da3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cf04f2f9dc91da3)]
    fn native_8cf04f2f9dc91da3(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cf04f2f9dc91da3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fea686432bf6896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FEA686432BF6896,
        GROUP_NAME,
        "count_javascript_pattern_8fea686432bf6896"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fea686432bf6896)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fea686432bf6896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fea686432bf6896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fea686432bf6896)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fea686432bf6896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fea686432bf6896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fea686432bf6896)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fea686432bf6896)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fea686432bf6896)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fea686432bf6896)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fea686432bf6896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fea686432bf6896)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fea686432bf6896)]
    fn native_8fea686432bf6896(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fea686432bf6896"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ae808f13d4f3751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6AE808F13D4F3751,
        GROUP_NAME,
        "count_javascript_b_w_s_w_6ae808f13d4f3751"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ae808f13d4f3751)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ae808f13d4f3751)]
    fn native_6ae808f13d4f3751(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ae808f13d4f3751"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e2a0c048b0908c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E2A0C048B0908C7,
        GROUP_NAME,
        "count_javascript_pattern_0e2a0c048b0908c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e2a0c048b0908c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e2a0c048b0908c7)]
    fn native_0e2a0c048b0908c7(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e2a0c048b0908c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9efcde8d1457659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9EFCDE8D1457659,
        GROUP_NAME,
        "count_javascript_r_n_n_r_b9efcde8d1457659"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9efcde8d1457659)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9efcde8d1457659)]
    fn native_b9efcde8d1457659(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9efcde8d1457659"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0513d00df355e87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0513D00DF355E87,
        GROUP_NAME,
        "count_javascript_s_c0513d00df355e87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0513d00df355e87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0513d00df355e87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0513d00df355e87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0513d00df355e87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0513d00df355e87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0513d00df355e87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0513d00df355e87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0513d00df355e87)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0513d00df355e87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0513d00df355e87)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0513d00df355e87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0513d00df355e87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0513d00df355e87)]
    fn native_c0513d00df355e87(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0513d00df355e87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83eb809b2e32354a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83EB809B2E32354A,
        GROUP_NAME,
        "count_javascript_s_astro_bin_astro_83eb809b2e32354a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::space_run(args = (8usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::alternating(args = (10usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83eb809b2e32354a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83eb809b2e32354a)]
    fn native_83eb809b2e32354a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83eb809b2e32354a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c67ee36a476eacc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C67EE36A476EACC6,
        GROUP_NAME,
        "count_javascript_p_l_p_n_c67ee36a476eacc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c67ee36a476eacc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c67ee36a476eacc6)]
    fn native_c67ee36a476eacc6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c67ee36a476eacc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_957a57d9db6b2c2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_957A57D9DB6B2C2F,
        GROUP_NAME,
        "count_javascript_r_n_n_r_957a57d9db6b2c2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_957a57d9db6b2c2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_957a57d9db6b2c2f)]
    fn native_957a57d9db6b2c2f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_957a57d9db6b2c2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf42b29c243d1e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF42B29C243D1E35,
        GROUP_NAME,
        "count_javascript_s_s_cf42b29c243d1e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf42b29c243d1e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf42b29c243d1e35)]
    fn native_cf42b29c243d1e35(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf42b29c243d1e35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5887f77dd3e05a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5887F77DD3E05A9,
        GROUP_NAME,
        "count_javascript_js_e5887f77dd3e05a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5887f77dd3e05a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5887f77dd3e05a9)]
    fn native_e5887f77dd3e05a9(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5887f77dd3e05a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f973c374a40087f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F973C374A40087F,
        GROUP_NAME,
        "count_javascript_d_0_e_6f973c374a40087f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f973c374a40087f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f973c374a40087f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f973c374a40087f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f973c374a40087f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f973c374a40087f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f973c374a40087f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f973c374a40087f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f973c374a40087f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f973c374a40087f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f973c374a40087f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f973c374a40087f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f973c374a40087f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f973c374a40087f)]
    fn native_6f973c374a40087f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f973c374a40087f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e05b51c19f5fb23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E05B51C19F5FB23,
        GROUP_NAME,
        "count_javascript_pattern_3e05b51c19f5fb23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e05b51c19f5fb23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e05b51c19f5fb23)]
    fn native_3e05b51c19f5fb23(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e05b51c19f5fb23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90db33848163d97a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90DB33848163D97A,
        GROUP_NAME,
        "count_javascript_w_baz_90db33848163d97a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90db33848163d97a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90db33848163d97a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90db33848163d97a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90db33848163d97a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90db33848163d97a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90db33848163d97a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90db33848163d97a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90db33848163d97a)]
    #[bench::space_run(args = (8usize), setup = setup_native_90db33848163d97a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90db33848163d97a)]
    #[bench::alternating(args = (10usize), setup = setup_native_90db33848163d97a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90db33848163d97a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90db33848163d97a)]
    fn native_90db33848163d97a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90db33848163d97a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35c2579406c4a83f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35C2579406C4A83F,
        GROUP_NAME,
        "count_javascript_s_0_deg_grad_35c2579406c4a83f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::space_run(args = (8usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::alternating(args = (10usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35c2579406c4a83f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35c2579406c4a83f)]
    fn native_35c2579406c4a83f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35c2579406c4a83f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6779b13817b5f9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6779B13817B5F9A,
        GROUP_NAME,
        "count_javascript_pattern_f6779b13817b5f9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6779b13817b5f9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6779b13817b5f9a)]
    fn native_f6779b13817b5f9a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6779b13817b5f9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8457a48af677bb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8457A48AF677BB3D,
        GROUP_NAME,
        "count_javascript_a_f0_9_1_8457a48af677bb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8457a48af677bb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8457a48af677bb3d)]
    fn native_8457a48af677bb3d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8457a48af677bb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b412cbc37a0970f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B412CBC37A0970F,
        GROUP_NAME,
        "count_javascript_a_f0_9_1_6b412cbc37a0970f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b412cbc37a0970f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b412cbc37a0970f)]
    fn native_6b412cbc37a0970f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b412cbc37a0970f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78487df1377a6b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78487DF1377A6B0B,
        GROUP_NAME,
        "count_javascript_s_d_d_d_78487df1377a6b0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78487df1377a6b0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78487df1377a6b0b)]
    fn native_78487df1377a6b0b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78487df1377a6b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b0b7c9bd7bbadd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B0B7C9BD7BBADD5,
        GROUP_NAME,
        "count_javascript_default_s_as_s_8b0b7c9bd7bbadd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b0b7c9bd7bbadd5)]
    fn native_8b0b7c9bd7bbadd5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b0b7c9bd7bbadd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0600aa5500e1f79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0600AA5500E1F79,
        GROUP_NAME,
        "count_javascript_even_odd_d_d_e0600aa5500e1f79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0600aa5500e1f79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0600aa5500e1f79)]
    fn native_e0600aa5500e1f79(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0600aa5500e1f79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00c2a93fcaaac038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00C2A93FCAAAC038,
        GROUP_NAME,
        "count_javascript_pattern_00c2a93fcaaac038"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::space_run(args = (8usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::alternating(args = (10usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00c2a93fcaaac038)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00c2a93fcaaac038)]
    fn native_00c2a93fcaaac038(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00c2a93fcaaac038"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a6a9dc3770a7bbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A6A9DC3770A7BBE,
        GROUP_NAME,
        "count_javascript_script_b_5a6a9dc3770a7bbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a6a9dc3770a7bbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a6a9dc3770a7bbe)]
    fn native_5a6a9dc3770a7bbe(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a6a9dc3770a7bbe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64a963dfa3588f67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64A963DFA3588F67,
        GROUP_NAME,
        "count_javascript_style_t_n_f_64a963dfa3588f67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::space_run(args = (8usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::alternating(args = (10usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64a963dfa3588f67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64a963dfa3588f67)]
    fn native_64a963dfa3588f67(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64a963dfa3588f67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09d21e286c92fdae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09D21E286C92FDAE,
        GROUP_NAME,
        "count_javascript_s_s_s_s_09d21e286c92fdae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::space_run(args = (8usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::alternating(args = (10usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09d21e286c92fdae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09d21e286c92fdae)]
    fn native_09d21e286c92fdae(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09d21e286c92fdae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80179e187c12343f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80179E187C12343F,
        GROUP_NAME,
        "count_javascript_pattern_80179e187c12343f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80179e187c12343f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80179e187c12343f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80179e187c12343f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80179e187c12343f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80179e187c12343f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80179e187c12343f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80179e187c12343f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80179e187c12343f)]
    #[bench::space_run(args = (8usize), setup = setup_native_80179e187c12343f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80179e187c12343f)]
    #[bench::alternating(args = (10usize), setup = setup_native_80179e187c12343f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80179e187c12343f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80179e187c12343f)]
    fn native_80179e187c12343f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80179e187c12343f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba9f6278491db9f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA9F6278491DB9F7,
        GROUP_NAME,
        "count_javascript_e_ba9f6278491db9f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba9f6278491db9f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba9f6278491db9f7)]
    fn native_ba9f6278491db9f7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba9f6278491db9f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b5385906eff7b3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B5385906EFF7B3D,
        GROUP_NAME,
        "count_javascript_a_z_2b5385906eff7b3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b5385906eff7b3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b5385906eff7b3d)]
    fn native_2b5385906eff7b3d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b5385906eff7b3d"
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
                criterion::BenchmarkId::new(NATIVE_B3BA1FF5823CBAF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3ba1ff5823cbaf1(regime);
                    bencher.iter(|| native_b3ba1ff5823cbaf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C70191BE6C64BA7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c70191be6c64ba7a(regime);
                    bencher.iter(|| native_c70191be6c64ba7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28285B77DC406F3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28285b77dc406f3b(regime);
                    bencher.iter(|| native_28285b77dc406f3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E309B06F1EAD581D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e309b06f1ead581d(regime);
                    bencher.iter(|| native_e309b06f1ead581d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CF04F2F9DC91DA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cf04f2f9dc91da3(regime);
                    bencher.iter(|| native_8cf04f2f9dc91da3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FEA686432BF6896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fea686432bf6896(regime);
                    bencher.iter(|| native_8fea686432bf6896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AE808F13D4F3751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ae808f13d4f3751(regime);
                    bencher.iter(|| native_6ae808f13d4f3751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E2A0C048B0908C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e2a0c048b0908c7(regime);
                    bencher.iter(|| native_0e2a0c048b0908c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9EFCDE8D1457659.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9efcde8d1457659(regime);
                    bencher.iter(|| native_b9efcde8d1457659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0513D00DF355E87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0513d00df355e87(regime);
                    bencher.iter(|| native_c0513d00df355e87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83EB809B2E32354A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83eb809b2e32354a(regime);
                    bencher.iter(|| native_83eb809b2e32354a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C67EE36A476EACC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c67ee36a476eacc6(regime);
                    bencher.iter(|| native_c67ee36a476eacc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_957A57D9DB6B2C2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_957a57d9db6b2c2f(regime);
                    bencher.iter(|| native_957a57d9db6b2c2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF42B29C243D1E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf42b29c243d1e35(regime);
                    bencher.iter(|| native_cf42b29c243d1e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5887F77DD3E05A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5887f77dd3e05a9(regime);
                    bencher.iter(|| native_e5887f77dd3e05a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F973C374A40087F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f973c374a40087f(regime);
                    bencher.iter(|| native_6f973c374a40087f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E05B51C19F5FB23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e05b51c19f5fb23(regime);
                    bencher.iter(|| native_3e05b51c19f5fb23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90DB33848163D97A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90db33848163d97a(regime);
                    bencher.iter(|| native_90db33848163d97a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35C2579406C4A83F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35c2579406c4a83f(regime);
                    bencher.iter(|| native_35c2579406c4a83f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6779B13817B5F9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6779b13817b5f9a(regime);
                    bencher.iter(|| native_f6779b13817b5f9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8457A48AF677BB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8457a48af677bb3d(regime);
                    bencher.iter(|| native_8457a48af677bb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B412CBC37A0970F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b412cbc37a0970f(regime);
                    bencher.iter(|| native_6b412cbc37a0970f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78487DF1377A6B0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78487df1377a6b0b(regime);
                    bencher.iter(|| native_78487df1377a6b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B0B7C9BD7BBADD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b0b7c9bd7bbadd5(regime);
                    bencher.iter(|| native_8b0b7c9bd7bbadd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0600AA5500E1F79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0600aa5500e1f79(regime);
                    bencher.iter(|| native_e0600aa5500e1f79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00C2A93FCAAAC038.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00c2a93fcaaac038(regime);
                    bencher.iter(|| native_00c2a93fcaaac038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A6A9DC3770A7BBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a6a9dc3770a7bbe(regime);
                    bencher.iter(|| native_5a6a9dc3770a7bbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64A963DFA3588F67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64a963dfa3588f67(regime);
                    bencher.iter(|| native_64a963dfa3588f67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09D21E286C92FDAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09d21e286c92fdae(regime);
                    bencher.iter(|| native_09d21e286c92fdae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80179E187C12343F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80179e187c12343f(regime);
                    bencher.iter(|| native_80179e187c12343f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA9F6278491DB9F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba9f6278491db9f7(regime);
                    bencher.iter(|| native_ba9f6278491db9f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B5385906EFF7B3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b5385906eff7b3d(regime);
                    bencher.iter(|| native_2b5385906eff7b3d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B3BA1FF5823CBAF1 , NATIVE_C70191BE6C64BA7A , NATIVE_28285B77DC406F3B , NATIVE_E309B06F1EAD581D , NATIVE_8CF04F2F9DC91DA3 , NATIVE_8FEA686432BF6896 , NATIVE_6AE808F13D4F3751 , NATIVE_0E2A0C048B0908C7 , NATIVE_B9EFCDE8D1457659 , NATIVE_C0513D00DF355E87 , NATIVE_83EB809B2E32354A , NATIVE_C67EE36A476EACC6 , NATIVE_957A57D9DB6B2C2F , NATIVE_CF42B29C243D1E35 , NATIVE_E5887F77DD3E05A9 , NATIVE_6F973C374A40087F , NATIVE_3E05B51C19F5FB23 , NATIVE_90DB33848163D97A , NATIVE_35C2579406C4A83F , NATIVE_F6779B13817B5F9A , NATIVE_8457A48AF677BB3D , NATIVE_6B412CBC37A0970F , NATIVE_78487DF1377A6B0B , NATIVE_8B0B7C9BD7BBADD5 , NATIVE_E0600AA5500E1F79 , NATIVE_00C2A93FCAAAC038 , NATIVE_5A6A9DC3770A7BBE , NATIVE_64A963DFA3588F67 , NATIVE_09D21E286C92FDAE , NATIVE_80179E187C12343F , NATIVE_BA9F6278491DB9F7 , NATIVE_2B5385906EFF7B3D] , } , } ,);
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
