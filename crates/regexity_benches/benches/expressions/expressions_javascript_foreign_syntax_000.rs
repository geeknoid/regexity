//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_foreign_syntax_000";
regexity::regex!(
    Native0,
    "#pragma unroll_loop_start\\s+for\\s*\\(\\s*int\\s+i\\s*=\\s*(\\d+)\\s*;\\s*i\\s*<\\s*(\\d+)\\s*;\\s*i\\s*\\+\\+\\s*\\)\\s*{([\\s\\S]+?)}\\s+#pragma unroll_loop_end",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?:'((?:\\\\[^]|[^'\\\\])*?)'|\"((?:\\\\[^]|[^\"\\\\])*?)\")",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?:\\0|^virtual:|^astro:)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:\\s|\\/\\/.*|\\/\\*[^]*?\\*\\/)*",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "([!()*?[\\\\\\]{}])", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "([\\0-\\x1f\\x7f]|^-?\\d)|^-$|[^\\x80-\\uFFFF\\w-]",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "([\\u001B\\u009B][[\\]()#?]*(?:(?:(?:[a-zA-Z\\d]*(?:;[-a-zA-Z\\d\\/#&.:=?%@~_]*)*)?\\u0007)|(?:(?:\\d{0,4}(?:;\\d{0,4})*)?[\\dA-PR-TZcf-ntqry=><~])))",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "([\\w-$]+\\b)(?:=(?:\"([^\"]*)\"|'([^']*)'|(\\S+)))?",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(`|\\${)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(`|\\${|\\\\)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, ",{}", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, ":([^]+)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "<!--[^]*?-->", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "<!--[^]*?-->|<script((?:\\s+[^=>'\"/\\s]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)|\\s+[^=>'\"/\\s]+)*\\s*)(?:\\/>|>([\\S\\s]*?)<\\/script>)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "<!--[^]*?-->|<style((?:\\s+[^=>'\"/\\s]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)|\\s+[^=>'\"/\\s]+)*\\s*)(?:\\/>|>([\\S\\s]*?)<\\/style>)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "<([a-z][^\\/\\0>\\x20\\t\\r\\n\\f]*)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "@type {(.+)}", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "@type {.+} (?:\\w+|\\[.*?\\]) - (.+)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "@tw-bucket(.*?){([\\s\\S]*)}",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "[ -,./:-@[\\]^`{-~]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "[(`.[+\\-/*%<>=,?^&]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "[*#[\\]_|`~]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "[.+?^${}()|[\\]\\\\]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "[.[].*$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "[:\\s\\n\\\\\",[\\]]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "[<>:\"|?*\\0]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "[[\\]]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "[\\0-\\uffff]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "[\\0\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007]",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "[\\\\[\\]]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "[\\s!-/:-@[-`{-~]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "[\\u001b\\u009b][[()#;?]*(?:[0-9]{1,4}(?:;[0-9]{0,4})*)?[0-9A-ORZcf-nqry=><]",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 338usize,
        id: "36493df409d50e2f",
        pattern: "#pragma unroll_loop_start\\s+for\\s*\\(\\s*int\\s+i\\s*=\\s*(\\d+)\\s*;\\s*i\\s*<\\s*(\\d+)\\s*;\\s*i\\s*\\+\\+\\s*\\)\\s*{([\\s\\S]+?)}\\s+#pragma unroll_loop_end",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
            "regex parse error:\n    #pragma unroll_loop_start\\s+for\\s*\\(\\s*int\\s+i\\s*=\\s*(\\d+)\\s*;\\s*i\\s*<\\s*(\\d+)\\s*;\\s*i\\s*\\+\\+\\s*\\)\\s*{([\\s\\S]+?)}\\s+#pragma unroll_loop_end\n                                                                                                          ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 847usize,
        id: "f0b7c859c7b58bb0",
        pattern: "(?:'((?:\\\\[^]|[^'\\\\])*?)'|\"((?:\\\\[^]|[^\"\\\\])*?)\")",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
            "regex parse error:\n    (?:'((?:\\\\[^]|[^'\\\\])*?)'|\"((?:\\\\[^]|[^\"\\\\])*?)\")\n                                     ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 977usize,
        id: "b8015d23b7449e19",
        pattern: "(?:\\0|^virtual:|^astro:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-config-alias/index.ts",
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
            "regex parse error:\n    (?:\\0|^virtual:|^astro:)\n       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1014usize,
        id: "e7ca277022960603",
        pattern: "(?:\\s|\\/\\/.*|\\/\\*[^]*?\\*\\/)*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
            "regex parse error:\n    (?:\\s|\\/\\/.*|\\/\\*[^]*?\\*\\/)*\n                     ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 2279usize,
        id: "259115c99fbb0039",
        pattern: "([!()*?[\\\\\\]{}])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-config/src/utils.ts",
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
            "regex parse error:\n    ([!()*?[\\\\\\]{}])\n     ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 2400usize,
        id: "7929cf8112552df2",
        pattern: "([\\0-\\x1f\\x7f]|^-?\\d)|^-$|[^\\x80-\\uFFFF\\w-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/selector/escapeSelector.js",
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
            "regex parse error:\n    ([\\0-\\x1f\\x7f]|^-?\\d)|^-$|[^\\x80-\\uFFFF\\w-]\n      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 2433usize,
        id: "4be6bf8918267e1c",
        pattern: "([\\u001B\\u009B][[\\]()#?]*(?:(?:(?:[a-zA-Z\\d]*(?:;[-a-zA-Z\\d\\/#&.:=?%@~_]*)*)?\\u0007)|(?:(?:\\d{0,4}(?:;\\d{0,4})*)?[\\dA-PR-TZcf-ntqry=><~])))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
            "regex parse error:\n    ([\\u001B\\u009B][[\\]()#?]*(?:(?:(?:[a-zA-Z\\d]*(?:;[-a-zA-Z\\d\\/#&.:=?%@~_]*)*)?\\u0007)|(?:(?:\\d{0,4}(?:;\\d{0,4})*)?[\\dA-PR-TZcf-ntqry=><~])))\n                   ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2441usize,
        id: "92a8d41f39e36a27",
        pattern: "([\\w-$]+\\b)(?:=(?:\"([^\"]*)\"|'([^']*)'|(\\S+)))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/preprocess/index.js",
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
            "regex parse error:\n    ([\\w-$]+\\b)(?:=(?:\"([^\"]*)\"|'([^']*)'|(\\S+)))?\n      ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 2991usize,
        id: "2060d502322fb073",
        pattern: "(`|\\${)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/scripts/process-messages/index.js",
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
            "regex parse error:\n    (`|\\${)\n          ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2992usize,
        id: "b309de93ef783307",
        pattern: "(`|\\${|\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/sanitize_template_string.js",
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
            "regex parse error:\n    (`|\\${|\\\\)\n          ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 3287usize,
        id: "e6683917e261fdb7",
        pattern: ",{}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
            "regex parse error:\n    ,{}\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 3716usize,
        id: "681ebd0fa9be8485",
        pattern: ":([^]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/normalizeProp.ts",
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
            "regex parse error:\n    :([^]+)\n      ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 4209usize,
        id: "75cbed0cbb61a66d",
        pattern: "<!--[^]*?-->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/server-renderer/src/helpers/ssrRenderSlot.ts",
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
            "regex parse error:\n    <!--[^]*?-->\n        ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 4210usize,
        id: "935f4c1d07d93855",
        pattern: "<!--[^]*?-->|<script((?:\\s+[^=>'\"/\\s]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)|\\s+[^=>'\"/\\s]+)*\\s*)(?:\\/>|>([\\S\\s]*?)<\\/script>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/preprocess/index.js",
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
            "regex parse error:\n    <!--[^]*?-->|<script((?:\\s+[^=>'\"/\\s]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)|\\s+[^=>'\"/\\s]+)*\\s*)(?:\\/>|>([\\S\\s]*?)<\\/script>)\n        ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 4212usize,
        id: "ca005e3f1f5100f1",
        pattern: "<!--[^]*?-->|<style((?:\\s+[^=>'\"/\\s]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)|\\s+[^=>'\"/\\s]+)*\\s*)(?:\\/>|>([\\S\\s]*?)<\\/style>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/preprocess/index.js",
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
            "regex parse error:\n    <!--[^]*?-->|<style((?:\\s+[^=>'\"/\\s]+=(?:\"[^\"]*\"|'[^']*'|[^>\\s]+)|\\s+[^=>'\"/\\s]+)*\\s*)(?:\\/>|>([\\S\\s]*?)<\\/style>)\n        ^^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 4261usize,
        id: "706c138bd562c081",
        pattern: "<([a-z][^\\/\\0>\\x20\\t\\r\\n\\f]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/manipulation/var/rtagName.js",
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
            "regex parse error:\n    <([a-z][^\\/\\0>\\x20\\t\\r\\n\\f]*)\n               ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 4580usize,
        id: "5b3e8b2ed7c1b037",
        pattern: "@type {(.+)}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
            "regex parse error:\n    @type {(.+)}\n           ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 4581usize,
        id: "c4132319046fb936",
        pattern: "@type {.+} (?:\\w+|\\[.*?\\]) - (.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
            "regex parse error:\n    @type {.+} (?:\\w+|\\[.*?\\]) - (.+)\n           ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 4579usize,
        id: "07de31c8082a70f2",
        pattern: "@tw-bucket(.*?){([\\s\\S]*)}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/format-nodes.ts",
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
            "regex parse error:\n    @tw-bucket(.*?){([\\s\\S]*)}\n                    ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 5289usize,
        id: "045795543390fbb8",
        pattern: "[ -,./:-@[\\]^`{-~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
            "regex parse error:\n    [ -,./:-@[\\]^`{-~]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 5396usize,
        id: "32088e02e56c8138",
        pattern: "[(`.[+\\-/*%<>=,?^&]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
            "regex parse error:\n    [(`.[+\\-/*%<>=,?^&]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 5398usize,
        id: "6dd9a665eb7107e7",
        pattern: "[*#[\\]_|`~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/tools/docgen/src/custom_markdown_documenter.ts",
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
            "regex parse error:\n    [*#[\\]_|`~]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 5455usize,
        id: "d5b6ac2bc3fc0420",
        pattern: "[.+?^${}()|[\\]\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/versioning/src/assembleReleasePlan.ts",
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
            "regex parse error:\n    [.+?^${}()|[\\]\\\\]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 5459usize,
        id: "fc8201c3e9ceba84",
        pattern: "[.[].*$",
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
            "regex parse error:\n    [.[].*$\n      ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 5534usize,
        id: "f4a02ad59d2be424",
        pattern: "[:\\s\\n\\\\\",[\\]]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
            "regex parse error:\n    [:\\s\\n\\\\\",[\\]]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 5541usize,
        id: "e7502a3211907030",
        pattern: "[<>:\"|?*\\0]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/pack-app/packApp.ts",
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
            "regex parse error:\n    [<>:\"|?*\\0]\n            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 5615usize,
        id: "5e7921e2894c1287",
        pattern: "[[\\]]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/preprocess.js",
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
            "regex parse error:\n    [[\\]]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 5628usize,
        id: "2330b44f5a480b49",
        pattern: "[\\0-\\uffff]",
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
            "regex parse error:\n    [\\0-\\uffff]\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 5632usize,
        id: "d9cdb03985174884",
        pattern: "[\\0\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/ModuleParseError.js",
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
            "regex parse error:\n    [\\0\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007]\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 5666usize,
        id: "173bc7f47138a0d7",
        pattern: "[\\\\[\\]]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
            "regex parse error:\n    [\\\\[\\]]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 5718usize,
        id: "6ffbbd6a15d886ae",
        pattern: "[\\s!-/:-@[-`{-~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-mock/src/index.ts",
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
            "regex parse error:\n    [\\s!-/:-@[-`{-~]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 5775usize,
        id: "0dc75b4def0bf851",
        pattern: "[\\u001b\\u009b][[()#;?]*(?:[0-9]{1,4}(?:;[0-9]{0,4})*)?[0-9A-ORZcf-nqry=><]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-libui/sources/components/ItemOptions.tsx",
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
            "regex parse error:\n    [\\u001b\\u009b][[()#;?]*(?:[0-9]{1,4}(?:;[0-9]{0,4})*)?[0-9A-ORZcf-nqry=><]\n                  ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_36493df409d50e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36493DF409D50E2F,
        GROUP_NAME,
        "count_javascript_pragma_unroll_loop_start_36493df409d50e2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36493df409d50e2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36493df409d50e2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36493df409d50e2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36493df409d50e2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36493df409d50e2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36493df409d50e2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36493df409d50e2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36493df409d50e2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_36493df409d50e2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36493df409d50e2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_36493df409d50e2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36493df409d50e2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36493df409d50e2f)]
    fn native_36493df409d50e2f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36493df409d50e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0b7c859c7b58bb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0B7C859C7B58BB0,
        GROUP_NAME,
        "count_javascript_pattern_f0b7c859c7b58bb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0b7c859c7b58bb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0b7c859c7b58bb0)]
    fn native_f0b7c859c7b58bb0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0b7c859c7b58bb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8015d23b7449e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8015D23B7449E19,
        GROUP_NAME,
        "count_javascript_0_virtual_astro_b8015d23b7449e19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8015d23b7449e19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8015d23b7449e19)]
    fn native_b8015d23b7449e19(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8015d23b7449e19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7ca277022960603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7CA277022960603,
        GROUP_NAME,
        "count_javascript_s_e7ca277022960603"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7ca277022960603)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7ca277022960603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7ca277022960603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7ca277022960603)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7ca277022960603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7ca277022960603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7ca277022960603)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7ca277022960603)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7ca277022960603)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7ca277022960603)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7ca277022960603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7ca277022960603)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7ca277022960603)]
    fn native_e7ca277022960603(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7ca277022960603"
        );
        std::hint::black_box(result)
    }
    fn setup_native_259115c99fbb0039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_259115C99FBB0039,
        GROUP_NAME,
        "count_javascript_pattern_259115c99fbb0039"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_259115c99fbb0039)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_259115c99fbb0039)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_259115c99fbb0039)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_259115c99fbb0039)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_259115c99fbb0039)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_259115c99fbb0039)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_259115c99fbb0039)]
    #[bench::zero_run(args = (7usize), setup = setup_native_259115c99fbb0039)]
    #[bench::space_run(args = (8usize), setup = setup_native_259115c99fbb0039)]
    #[bench::newline_run(args = (9usize), setup = setup_native_259115c99fbb0039)]
    #[bench::alternating(args = (10usize), setup = setup_native_259115c99fbb0039)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_259115c99fbb0039)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_259115c99fbb0039)]
    fn native_259115c99fbb0039(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_259115c99fbb0039"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7929cf8112552df2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7929CF8112552DF2,
        GROUP_NAME,
        "count_javascript_0_x1f_x7f_d_7929cf8112552df2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7929cf8112552df2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7929cf8112552df2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7929cf8112552df2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7929cf8112552df2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7929cf8112552df2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7929cf8112552df2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7929cf8112552df2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7929cf8112552df2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7929cf8112552df2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7929cf8112552df2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7929cf8112552df2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7929cf8112552df2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7929cf8112552df2)]
    fn native_7929cf8112552df2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7929cf8112552df2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4be6bf8918267e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BE6BF8918267E1C,
        GROUP_NAME,
        "count_javascript_u001b_u009b_a_za_4be6bf8918267e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4be6bf8918267e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4be6bf8918267e1c)]
    fn native_4be6bf8918267e1c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4be6bf8918267e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92a8d41f39e36a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92A8D41F39E36A27,
        GROUP_NAME,
        "count_javascript_w_b_s_92a8d41f39e36a27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::space_run(args = (8usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::alternating(args = (10usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92a8d41f39e36a27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92a8d41f39e36a27)]
    fn native_92a8d41f39e36a27(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92a8d41f39e36a27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2060d502322fb073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2060D502322FB073,
        GROUP_NAME,
        "count_javascript_pattern_2060d502322fb073"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2060d502322fb073)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2060d502322fb073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2060d502322fb073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2060d502322fb073)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2060d502322fb073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2060d502322fb073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2060d502322fb073)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2060d502322fb073)]
    #[bench::space_run(args = (8usize), setup = setup_native_2060d502322fb073)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2060d502322fb073)]
    #[bench::alternating(args = (10usize), setup = setup_native_2060d502322fb073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2060d502322fb073)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2060d502322fb073)]
    fn native_2060d502322fb073(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2060d502322fb073"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b309de93ef783307(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B309DE93EF783307,
        GROUP_NAME,
        "count_javascript_pattern_b309de93ef783307"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b309de93ef783307)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b309de93ef783307)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b309de93ef783307)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b309de93ef783307)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b309de93ef783307)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b309de93ef783307)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b309de93ef783307)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b309de93ef783307)]
    #[bench::space_run(args = (8usize), setup = setup_native_b309de93ef783307)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b309de93ef783307)]
    #[bench::alternating(args = (10usize), setup = setup_native_b309de93ef783307)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b309de93ef783307)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b309de93ef783307)]
    fn native_b309de93ef783307(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b309de93ef783307"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6683917e261fdb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6683917E261FDB7,
        GROUP_NAME,
        "count_javascript_pattern_e6683917e261fdb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6683917e261fdb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6683917e261fdb7)]
    fn native_e6683917e261fdb7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6683917e261fdb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_681ebd0fa9be8485(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_681EBD0FA9BE8485,
        GROUP_NAME,
        "count_javascript_pattern_681ebd0fa9be8485"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::zero_run(args = (7usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::space_run(args = (8usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::newline_run(args = (9usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::alternating(args = (10usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_681ebd0fa9be8485)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_681ebd0fa9be8485)]
    fn native_681ebd0fa9be8485(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_681ebd0fa9be8485"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75cbed0cbb61a66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75CBED0CBB61A66D,
        GROUP_NAME,
        "count_javascript_pattern_75cbed0cbb61a66d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::space_run(args = (8usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::alternating(args = (10usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75cbed0cbb61a66d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75cbed0cbb61a66d)]
    fn native_75cbed0cbb61a66d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75cbed0cbb61a66d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_935f4c1d07d93855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_935F4C1D07D93855,
        GROUP_NAME,
        "count_javascript_script_s_s_s_935f4c1d07d93855"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::zero_run(args = (7usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::space_run(args = (8usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::newline_run(args = (9usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::alternating(args = (10usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_935f4c1d07d93855)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_935f4c1d07d93855)]
    fn native_935f4c1d07d93855(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_935f4c1d07d93855"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca005e3f1f5100f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA005E3F1F5100F1,
        GROUP_NAME,
        "count_javascript_style_s_s_s_ca005e3f1f5100f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca005e3f1f5100f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca005e3f1f5100f1)]
    fn native_ca005e3f1f5100f1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca005e3f1f5100f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_706c138bd562c081(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_706C138BD562C081,
        GROUP_NAME,
        "count_javascript_a_z_0_x20_706c138bd562c081"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_706c138bd562c081)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_706c138bd562c081)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_706c138bd562c081)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_706c138bd562c081)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_706c138bd562c081)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_706c138bd562c081)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_706c138bd562c081)]
    #[bench::zero_run(args = (7usize), setup = setup_native_706c138bd562c081)]
    #[bench::space_run(args = (8usize), setup = setup_native_706c138bd562c081)]
    #[bench::newline_run(args = (9usize), setup = setup_native_706c138bd562c081)]
    #[bench::alternating(args = (10usize), setup = setup_native_706c138bd562c081)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_706c138bd562c081)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_706c138bd562c081)]
    fn native_706c138bd562c081(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_706c138bd562c081"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b3e8b2ed7c1b037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B3E8B2ED7C1B037,
        GROUP_NAME,
        "count_javascript_type_5b3e8b2ed7c1b037"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b3e8b2ed7c1b037)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b3e8b2ed7c1b037)]
    fn native_5b3e8b2ed7c1b037(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b3e8b2ed7c1b037"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4132319046fb936(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4132319046FB936,
        GROUP_NAME,
        "count_javascript_type_w_c4132319046fb936"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4132319046fb936)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4132319046fb936)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4132319046fb936)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4132319046fb936)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4132319046fb936)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4132319046fb936)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4132319046fb936)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4132319046fb936)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4132319046fb936)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4132319046fb936)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4132319046fb936)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4132319046fb936)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4132319046fb936)]
    fn native_c4132319046fb936(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4132319046fb936"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07de31c8082a70f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07DE31C8082A70F2,
        GROUP_NAME,
        "count_javascript_tw_bucket_s_s_07de31c8082a70f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07de31c8082a70f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07de31c8082a70f2)]
    fn native_07de31c8082a70f2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07de31c8082a70f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_045795543390fbb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_045795543390FBB8,
        GROUP_NAME,
        "count_javascript_pattern_045795543390fbb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_045795543390fbb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_045795543390fbb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_045795543390fbb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_045795543390fbb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_045795543390fbb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_045795543390fbb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_045795543390fbb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_045795543390fbb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_045795543390fbb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_045795543390fbb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_045795543390fbb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_045795543390fbb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_045795543390fbb8)]
    fn native_045795543390fbb8(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_045795543390fbb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32088e02e56c8138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32088E02E56C8138,
        GROUP_NAME,
        "count_javascript_pattern_32088e02e56c8138"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32088e02e56c8138)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32088e02e56c8138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32088e02e56c8138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32088e02e56c8138)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32088e02e56c8138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32088e02e56c8138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32088e02e56c8138)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32088e02e56c8138)]
    #[bench::space_run(args = (8usize), setup = setup_native_32088e02e56c8138)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32088e02e56c8138)]
    #[bench::alternating(args = (10usize), setup = setup_native_32088e02e56c8138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32088e02e56c8138)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32088e02e56c8138)]
    fn native_32088e02e56c8138(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32088e02e56c8138"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dd9a665eb7107e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DD9A665EB7107E7,
        GROUP_NAME,
        "count_javascript_pattern_6dd9a665eb7107e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dd9a665eb7107e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dd9a665eb7107e7)]
    fn native_6dd9a665eb7107e7(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dd9a665eb7107e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5b6ac2bc3fc0420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5B6AC2BC3FC0420,
        GROUP_NAME,
        "count_javascript_pattern_d5b6ac2bc3fc0420"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5b6ac2bc3fc0420)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5b6ac2bc3fc0420)]
    fn native_d5b6ac2bc3fc0420(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5b6ac2bc3fc0420"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc8201c3e9ceba84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC8201C3E9CEBA84,
        GROUP_NAME,
        "count_javascript_pattern_fc8201c3e9ceba84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc8201c3e9ceba84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc8201c3e9ceba84)]
    fn native_fc8201c3e9ceba84(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc8201c3e9ceba84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4a02ad59d2be424(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4A02AD59D2BE424,
        GROUP_NAME,
        "count_javascript_s_n_f4a02ad59d2be424"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4a02ad59d2be424)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4a02ad59d2be424)]
    fn native_f4a02ad59d2be424(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4a02ad59d2be424"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7502a3211907030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7502A3211907030,
        GROUP_NAME,
        "count_javascript_0_e7502a3211907030"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7502a3211907030)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7502a3211907030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7502a3211907030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7502a3211907030)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7502a3211907030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7502a3211907030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7502a3211907030)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7502a3211907030)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7502a3211907030)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7502a3211907030)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7502a3211907030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7502a3211907030)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7502a3211907030)]
    fn native_e7502a3211907030(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7502a3211907030"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e7921e2894c1287(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E7921E2894C1287,
        GROUP_NAME,
        "count_javascript_pattern_5e7921e2894c1287"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e7921e2894c1287)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e7921e2894c1287)]
    fn native_5e7921e2894c1287(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e7921e2894c1287"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2330b44f5a480b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2330B44F5A480B49,
        GROUP_NAME,
        "count_javascript_0_uffff_2330b44f5a480b49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::space_run(args = (8usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::alternating(args = (10usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2330b44f5a480b49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2330b44f5a480b49)]
    fn native_2330b44f5a480b49(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2330b44f5a480b49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9cdb03985174884(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9CDB03985174884,
        GROUP_NAME,
        "count_javascript_0_u0001_u0002_u0003_d9cdb03985174884"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9cdb03985174884)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9cdb03985174884)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9cdb03985174884)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9cdb03985174884)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9cdb03985174884)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9cdb03985174884)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9cdb03985174884)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9cdb03985174884)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9cdb03985174884)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9cdb03985174884)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9cdb03985174884)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9cdb03985174884)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9cdb03985174884)]
    fn native_d9cdb03985174884(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9cdb03985174884"
        );
        std::hint::black_box(result)
    }
    fn setup_native_173bc7f47138a0d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_173BC7F47138A0D7,
        GROUP_NAME,
        "count_javascript_pattern_173bc7f47138a0d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_173bc7f47138a0d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_173bc7f47138a0d7)]
    fn native_173bc7f47138a0d7(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_173bc7f47138a0d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ffbbd6a15d886ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FFBBD6A15D886AE,
        GROUP_NAME,
        "count_javascript_s_6ffbbd6a15d886ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ffbbd6a15d886ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ffbbd6a15d886ae)]
    fn native_6ffbbd6a15d886ae(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ffbbd6a15d886ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0dc75b4def0bf851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DC75B4DEF0BF851,
        GROUP_NAME,
        "count_javascript_u001b_u009b_0_9_0dc75b4def0bf851"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::space_run(args = (8usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::alternating(args = (10usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0dc75b4def0bf851)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0dc75b4def0bf851)]
    fn native_0dc75b4def0bf851(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0dc75b4def0bf851"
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
                criterion::BenchmarkId::new(NATIVE_36493DF409D50E2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36493df409d50e2f(regime);
                    bencher.iter(|| native_36493df409d50e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0B7C859C7B58BB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0b7c859c7b58bb0(regime);
                    bencher.iter(|| native_f0b7c859c7b58bb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8015D23B7449E19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8015d23b7449e19(regime);
                    bencher.iter(|| native_b8015d23b7449e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7CA277022960603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7ca277022960603(regime);
                    bencher.iter(|| native_e7ca277022960603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_259115C99FBB0039.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_259115c99fbb0039(regime);
                    bencher.iter(|| native_259115c99fbb0039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7929CF8112552DF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7929cf8112552df2(regime);
                    bencher.iter(|| native_7929cf8112552df2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BE6BF8918267E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4be6bf8918267e1c(regime);
                    bencher.iter(|| native_4be6bf8918267e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92A8D41F39E36A27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92a8d41f39e36a27(regime);
                    bencher.iter(|| native_92a8d41f39e36a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2060D502322FB073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2060d502322fb073(regime);
                    bencher.iter(|| native_2060d502322fb073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B309DE93EF783307.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b309de93ef783307(regime);
                    bencher.iter(|| native_b309de93ef783307(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6683917E261FDB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6683917e261fdb7(regime);
                    bencher.iter(|| native_e6683917e261fdb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_681EBD0FA9BE8485.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_681ebd0fa9be8485(regime);
                    bencher.iter(|| native_681ebd0fa9be8485(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75CBED0CBB61A66D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75cbed0cbb61a66d(regime);
                    bencher.iter(|| native_75cbed0cbb61a66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_935F4C1D07D93855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_935f4c1d07d93855(regime);
                    bencher.iter(|| native_935f4c1d07d93855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA005E3F1F5100F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca005e3f1f5100f1(regime);
                    bencher.iter(|| native_ca005e3f1f5100f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_706C138BD562C081.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_706c138bd562c081(regime);
                    bencher.iter(|| native_706c138bd562c081(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B3E8B2ED7C1B037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b3e8b2ed7c1b037(regime);
                    bencher.iter(|| native_5b3e8b2ed7c1b037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4132319046FB936.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4132319046fb936(regime);
                    bencher.iter(|| native_c4132319046fb936(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07DE31C8082A70F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07de31c8082a70f2(regime);
                    bencher.iter(|| native_07de31c8082a70f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_045795543390FBB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_045795543390fbb8(regime);
                    bencher.iter(|| native_045795543390fbb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32088E02E56C8138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32088e02e56c8138(regime);
                    bencher.iter(|| native_32088e02e56c8138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DD9A665EB7107E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dd9a665eb7107e7(regime);
                    bencher.iter(|| native_6dd9a665eb7107e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5B6AC2BC3FC0420.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5b6ac2bc3fc0420(regime);
                    bencher.iter(|| native_d5b6ac2bc3fc0420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC8201C3E9CEBA84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc8201c3e9ceba84(regime);
                    bencher.iter(|| native_fc8201c3e9ceba84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4A02AD59D2BE424.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4a02ad59d2be424(regime);
                    bencher.iter(|| native_f4a02ad59d2be424(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7502A3211907030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7502a3211907030(regime);
                    bencher.iter(|| native_e7502a3211907030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E7921E2894C1287.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e7921e2894c1287(regime);
                    bencher.iter(|| native_5e7921e2894c1287(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2330B44F5A480B49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2330b44f5a480b49(regime);
                    bencher.iter(|| native_2330b44f5a480b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9CDB03985174884.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9cdb03985174884(regime);
                    bencher.iter(|| native_d9cdb03985174884(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_173BC7F47138A0D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_173bc7f47138a0d7(regime);
                    bencher.iter(|| native_173bc7f47138a0d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FFBBD6A15D886AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ffbbd6a15d886ae(regime);
                    bencher.iter(|| native_6ffbbd6a15d886ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DC75B4DEF0BF851.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0dc75b4def0bf851(regime);
                    bencher.iter(|| native_0dc75b4def0bf851(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_36493DF409D50E2F , NATIVE_F0B7C859C7B58BB0 , NATIVE_B8015D23B7449E19 , NATIVE_E7CA277022960603 , NATIVE_259115C99FBB0039 , NATIVE_7929CF8112552DF2 , NATIVE_4BE6BF8918267E1C , NATIVE_92A8D41F39E36A27 , NATIVE_2060D502322FB073 , NATIVE_B309DE93EF783307 , NATIVE_E6683917E261FDB7 , NATIVE_681EBD0FA9BE8485 , NATIVE_75CBED0CBB61A66D , NATIVE_935F4C1D07D93855 , NATIVE_CA005E3F1F5100F1 , NATIVE_706C138BD562C081 , NATIVE_5B3E8B2ED7C1B037 , NATIVE_C4132319046FB936 , NATIVE_07DE31C8082A70F2 , NATIVE_045795543390FBB8 , NATIVE_32088E02E56C8138 , NATIVE_6DD9A665EB7107E7 , NATIVE_D5B6AC2BC3FC0420 , NATIVE_FC8201C3E9CEBA84 , NATIVE_F4A02AD59D2BE424 , NATIVE_E7502A3211907030 , NATIVE_5E7921E2894C1287 , NATIVE_2330B44F5A480B49 , NATIVE_D9CDB03985174884 , NATIVE_173BC7F47138A0D7 , NATIVE_6FFBBD6A15D886AE , NATIVE_0DC75B4DEF0BF851] , } , } ,);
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
