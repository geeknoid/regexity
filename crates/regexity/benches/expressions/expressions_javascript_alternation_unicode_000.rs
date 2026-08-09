//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_000";
regexity::regex!(
    Native0,
    "(([A-Za-z]:)?\\/.*((__virtual__)|(\\$\\$virtual)|(\\.zip)).*\\.[\\w:]+)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(([A-Za-z]:)?\\/.*((__virtual__)|(\\$\\$virtual)|(\\.zip)).*\\.[\\w:]+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([^\\w\\s]|\\s+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([^\\w\\s]|\\s+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\s|\\/|>)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\s|\\/|>)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\/>|[\\s\"'=<>`])", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\/>|[\\s\"'=<>`])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(@astrojs\\/[\\w-]+)\\/(server|client|index)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(@astrojs\\/[\\w-]+)\\/(server|client|index)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(.*?)\\s+(in|of)\\s+(.*)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(.*?)\\s+(in|of)\\s+(.*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "([\\s\\S]*?)\\s+(?:in|of)\\s+(\\S[\\s\\S]*)",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "([\\s\\S]*?)\\s+(?:in|of)\\s+(\\S[\\s\\S]*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "([Ff]ix(es|ed)?|([Cc]lose|[Rr]esolve)[ds]?) #(\\d+)",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "([Ff]ix(es|ed)?|([Cc]lose|[Rr]esolve)[ds]?) #(\\d+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(\\p{Uppercase_Letter}+|\\p{Lowercase_Letter}|\\d)(\\p{Uppercase_Letter}+)",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(\\p{Uppercase_Letter}+|\\p{Lowercase_Letter}|\\d)(\\p{Uppercase_Letter}+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(\\.|x-).*", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(\\.|x-).*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(get_by_role|getByRole)\\s*\\(\\s*(?:[\"'`])([^'\"`]+)['\"`]",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(get_by_role|getByRole)\\s*\\(\\s*(?:[\"'`])([^'\"`]+)['\"`]",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(edge|trident)\\/(\\d+)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(edge|trident)\\/(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(param|option): (.*)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(param|option): (.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(API|JS|CDP|[A-Z])([^\\d]+)\\d?\\.(.*)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(API|JS|CDP|[A-Z])([^\\d]+)\\d?\\.(.*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(API|JS|CDP|[A-Z])(.*)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(API|JS|CDP|[A-Z])(.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(event|method|property|async method|optional method|optional async method): ([^.]+)\\.(.*)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(event|method|property|async method|optional method|optional async method): ([^.]+)\\.(.*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:[^\\\\]|(?<previousEscape>\\\\.))*?(?<decimalEscape>\\\\[89])",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:[^\\\\]|(?<previousEscape>\\\\.))*?(?<decimalEscape>\\\\[89])",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[ \\t]*<link[^>]*rel\\s*=\\s*(?:\"modulepreload\"|'modulepreload'|modulepreload)[\\s\\S]*?>",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "[ \\t]*<link[^>]*rel\\s*=\\s*(?:\"modulepreload\"|'modulepreload'|modulepreload)[\\s\\S]*?>",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "[ \\t]*<script[^>]*type\\s*=\\s*(?:\"module\"|'module'|module)[^>]*>",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "[ \\t]*<script[^>]*type\\s*=\\s*(?:\"module\"|'module'|module)[^>]*>",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[ \\t]*<script[^>]*type\\s*=\\s*(?:\"importmap\"|'importmap'|importmap)[^>]*>.*?<\\/script>",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "[ \\t]*<script[^>]*type\\s*=\\s*(?:\"importmap\"|'importmap'|importmap)[^>]*>.*?<\\/script>",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\s*(>>>>?|[\\s>+~])\\s*", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\s*(>>>>?|[\\s>+~])\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\s*at.*\\(?(:\\d*:\\d*|native)\\)?",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\s*at.*\\(?(:\\d*:\\d*|native)\\)?",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\s*--experimental-package-map(?:=|\\s+)(?:\"[^\"]*\"|'[^']*'|\\S+)\\s*",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\s*--experimental-package-map(?:=|\\s+)(?:\"[^\"]*\"|'[^']*'|\\S+)\\s*",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "[+-]?(?:\\d*\\.|)\\d+(?:[eE][+-]?\\d+|)",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "[+-]?(?:\\d*\\.|)\\d+(?:[eE][+-]?\\d+|)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?:file:\\/\\/)?(?:[a-zA-Z]:\\\\|\\/).*?:\\d+:\\d+",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?:file:\\/\\/)?(?:[a-zA-Z]:\\\\|\\/).*?:\\d+:\\d+",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    " ((?:https?|ftp):\\/\\/[-\\w+&@#\\\\/%?=~|!:,.;]*[-\\w+&@#\\\\/%=~|])",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    " ((?:https?|ftp):\\/\\/[-\\w+&@#\\\\/%?=~|!:,.;]*[-\\w+&@#\\\\/%=~|])",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\/((?:src|chunks)\\/.*?):\\d+:\\d+",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\/((?:src|chunks)\\/.*?):\\d+:\\d+",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\[(.+?\\(.+?\\)|.+?)\\]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\[(.+?\\(.+?\\)|.+?)\\]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\\\([0-9a-f]{1,6}[ \\t\\n\\r\\f]?|[\\s\\S])",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\\\([0-9a-f]{1,6}[ \\t\\n\\r\\f]?|[\\s\\S])",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\\\([\\dA-Fa-f]{1,6}[\\t\\n\\f\\r ]?|[\\S\\s])",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\\\([\\dA-Fa-f]{1,6}[\\t\\n\\f\\r ]?|[\\S\\s])",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "es(6|\\d{4})", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "es(6|\\d{4})", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "getby(placeholder|alt|title)(?:text)?\\(([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "getby(placeholder|alt|title)(?:text)?\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 586usize,
        id: "27087f24d14de9ba",
        pattern: "(([A-Za-z]:)?\\/.*((__virtual__)|(\\$\\$virtual)|(\\.zip)).*\\.[\\w:]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/vscode-zipfs/sources/TerminalLinkProvider.ts",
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
        index: 2528usize,
        id: "b9f9ca059d1710d6",
        pattern: "([^\\w\\s]|\\s+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/utils/mapped_code.js",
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
        index: 2840usize,
        id: "a5b4a8879bca5718",
        pattern: "(\\s|\\/|>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 2635usize,
        id: "8219fd31f5009ee2",
        pattern: "(\\/>|[\\s\"'=<>`])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 1787usize,
        id: "68875c1b79b62c5e",
        pattern: "(@astrojs\\/[\\w-]+)\\/(server|client|index)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 687usize,
        id: "9d58df9b3fbd9a23",
        pattern: "(.*?)\\s+(in|of)\\s+(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed/vue-v-for-directive.js",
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
        index: 2430usize,
        id: "51d58c8dea77a9cd",
        pattern: "([\\s\\S]*?)\\s+(?:in|of)\\s+(\\S[\\s\\S]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
        index: 2382usize,
        id: "c52e481fc617fd4d",
        pattern: "([Ff]ix(es|ed)?|([Cc]lose|[Rr]esolve)[ds]?) #(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/release-helpers.js",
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
        index: 2807usize,
        id: "30399da9897e4265",
        pattern: "(\\p{Uppercase_Letter}+|\\p{Lowercase_Letter}|\\d)(\\p{Uppercase_Letter}+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/cli.js",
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
        index: 2634usize,
        id: "c19dd1a069a82283",
        pattern: "(\\.|x-).*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/mimeTypes.js",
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
        index: 3063usize,
        id: "fb7761b505881f31",
        pattern: "(get_by_role|getByRole)\\s*\\(\\s*(?:[\"'`])([^'\"`]+)['\"`]",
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
        index: 3042usize,
        id: "e8fcad9e60b718a0",
        pattern: "(edge|trident)\\/(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io/client-dist/socket.io.js",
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
        index: 3165usize,
        id: "6ef2ca905e0e1a75",
        pattern: "(param|option): (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 1810usize,
        id: "73d02f56e547d136",
        pattern: "(API|JS|CDP|[A-Z])([^\\d]+)\\d?\\.(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/client/clientStackTrace.ts",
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
        index: 1809usize,
        id: "a32e3b4c2fc4d101",
        pattern: "(API|JS|CDP|[A-Z])(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/documentation.js",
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
        index: 3047usize,
        id: "3343620aea1acd46",
        pattern: "(event|method|property|async method|optional method|optional async method): ([^.]+)\\.(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 944usize,
        id: "b677cc29b58766bd",
        pattern: "(?:[^\\\\]|(?<previousEscape>\\\\.))*?(?<decimalEscape>\\\\[89])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-nonoctal-decimal-escape.js",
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
        index: 5308usize,
        id: "27c2c971e20c5377",
        pattern: "[ \\t]*<link[^>]*rel\\s*=\\s*(?:\"modulepreload\"|'modulepreload'|modulepreload)[\\s\\S]*?>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 5310usize,
        id: "b107745f90861e5d",
        pattern: "[ \\t]*<script[^>]*type\\s*=\\s*(?:\"module\"|'module'|module)[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 5309usize,
        id: "7c1a8fbd084d7a75",
        pattern: "[ \\t]*<script[^>]*type\\s*=\\s*(?:\"importmap\"|'importmap'|importmap)[^>]*>.*?<\\/script>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 8179usize,
        id: "98d4a666d1bcc499",
        pattern: "\\s*(>>>>?|[\\s>+~])\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/common/PSelectorParser.ts",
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
        index: 8276usize,
        id: "10a0961f84698fc6",
        pattern: "\\s*at.*\\(?(:\\d*:\\d*|native)\\)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 8222usize,
        id: "26323c1bf7527689",
        pattern: "\\s*--experimental-package-map(?:=|\\s+)(?:\"[^\"]*\"|'[^']*'|\\S+)\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-pnp/sources/index.ts",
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
        index: 5407usize,
        id: "c80de4fc98fa15db",
        pattern: "[+-]?(?:\\d*\\.|)\\d+(?:[eE][+-]?\\d+|)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/var/pnum.js",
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
        index: 1092usize,
        id: "f6312ddf1d668650",
        pattern: "(?:file:\\/\\/)?(?:[a-zA-Z]:\\\\|\\/).*?:\\d+:\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/client/overlay.ts",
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
        index: 98usize,
        id: "32990b83de4f2da9",
        pattern: " ((?:https?|ftp):\\/\\/[-\\w+&@#\\\\/%?=~|!:,.;]*[-\\w+&@#\\\\/%=~|])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/runtime.ts",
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
        index: 6799usize,
        id: "ecd238d4bb263959",
        pattern: "\\/((?:src|chunks)\\/.*?):\\d+:\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/config.ts",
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
        index: 7325usize,
        id: "d9b0efd5dedf2db1",
        pattern: "\\[(.+?\\(.+?\\)|.+?)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/parts.ts",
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
        index: 7480usize,
        id: "ec12579f7bfe6ee4",
        pattern: "\\\\([0-9a-f]{1,6}[ \\t\\n\\r\\f]?|[\\s\\S])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 7486usize,
        id: "7958401f9f912d06",
        pattern: "\\\\([\\dA-Fa-f]{1,6}[\\t\\n\\f\\r ]?|[\\S\\s])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/escape.ts",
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
        index: 13239usize,
        id: "bb671bdc6f3a9220",
        pattern: "es(6|\\d{4})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 13316usize,
        id: "a3fe35432adc6817",
        pattern: "getby(placeholder|alt|title)(?:text)?\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
    fn setup_native_27087f24d14de9ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27087F24D14DE9BA,
        GROUP_NAME,
        "count_javascript_a_za_z_virtual_27087f24d14de9ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27087f24d14de9ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27087f24d14de9ba)]
    fn native_27087f24d14de9ba(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27087f24d14de9ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27087f24d14de9ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27087F24D14DE9BA,
        GROUP_NAME,
        "count_rust_a_za_z_virtual_27087f24d14de9ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27087f24d14de9ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27087f24d14de9ba)]
    fn rust_27087f24d14de9ba(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27087f24d14de9ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27087f24d14de9ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27087F24D14DE9BA,
        GROUP_NAME,
        "count_rust_a_za_z_virtual_27087f24d14de9ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27087f24d14de9ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27087f24d14de9ba)]
    fn reference_27087f24d14de9ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27087f24d14de9ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9f9ca059d1710d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9F9CA059D1710D6,
        GROUP_NAME,
        "count_javascript_w_s_s_b9f9ca059d1710d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9f9ca059d1710d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9f9ca059d1710d6)]
    fn native_b9f9ca059d1710d6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9f9ca059d1710d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9f9ca059d1710d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B9F9CA059D1710D6, GROUP_NAME, "count_rust_w_s_s_b9f9ca059d1710d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9f9ca059d1710d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9f9ca059d1710d6)]
    fn rust_b9f9ca059d1710d6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9f9ca059d1710d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9f9ca059d1710d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9F9CA059D1710D6,
        GROUP_NAME,
        "count_rust_w_s_s_b9f9ca059d1710d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9f9ca059d1710d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9f9ca059d1710d6)]
    fn reference_b9f9ca059d1710d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9f9ca059d1710d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5b4a8879bca5718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5B4A8879BCA5718,
        GROUP_NAME,
        "count_javascript_s_a5b4a8879bca5718"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5b4a8879bca5718)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5b4a8879bca5718)]
    fn native_a5b4a8879bca5718(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5b4a8879bca5718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5b4a8879bca5718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5B4A8879BCA5718, GROUP_NAME, "count_rust_s_a5b4a8879bca5718")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5b4a8879bca5718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5b4a8879bca5718)]
    fn rust_a5b4a8879bca5718(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5b4a8879bca5718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5b4a8879bca5718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5B4A8879BCA5718,
        GROUP_NAME,
        "count_rust_s_a5b4a8879bca5718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5b4a8879bca5718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5b4a8879bca5718)]
    fn reference_a5b4a8879bca5718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5b4a8879bca5718"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8219fd31f5009ee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8219FD31F5009EE2,
        GROUP_NAME,
        "count_javascript_s_8219fd31f5009ee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8219fd31f5009ee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8219fd31f5009ee2)]
    fn native_8219fd31f5009ee2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8219fd31f5009ee2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8219fd31f5009ee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8219FD31F5009EE2, GROUP_NAME, "count_rust_s_8219fd31f5009ee2")]
    #[bench::empty(args = (0usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8219fd31f5009ee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8219fd31f5009ee2)]
    fn rust_8219fd31f5009ee2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8219fd31f5009ee2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8219fd31f5009ee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8219FD31F5009EE2,
        GROUP_NAME,
        "count_rust_s_8219fd31f5009ee2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8219fd31f5009ee2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8219fd31f5009ee2)]
    fn reference_8219fd31f5009ee2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8219fd31f5009ee2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68875c1b79b62c5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68875C1B79B62C5E,
        GROUP_NAME,
        "count_javascript_astrojs_w_server_client_68875c1b79b62c5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68875c1b79b62c5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68875c1b79b62c5e)]
    fn native_68875c1b79b62c5e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68875c1b79b62c5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68875c1b79b62c5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68875C1B79B62C5E,
        GROUP_NAME,
        "count_rust_astrojs_w_server_client_68875c1b79b62c5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68875c1b79b62c5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68875c1b79b62c5e)]
    fn rust_68875c1b79b62c5e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68875c1b79b62c5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68875c1b79b62c5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68875C1B79B62C5E,
        GROUP_NAME,
        "count_rust_astrojs_w_server_client_68875c1b79b62c5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68875c1b79b62c5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68875c1b79b62c5e)]
    fn reference_68875c1b79b62c5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68875c1b79b62c5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d58df9b3fbd9a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D58DF9B3FBD9A23,
        GROUP_NAME,
        "count_javascript_s_in_of_s_9d58df9b3fbd9a23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d58df9b3fbd9a23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d58df9b3fbd9a23)]
    fn native_9d58df9b3fbd9a23(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d58df9b3fbd9a23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d58df9b3fbd9a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D58DF9B3FBD9A23,
        GROUP_NAME,
        "count_rust_s_in_of_s_9d58df9b3fbd9a23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d58df9b3fbd9a23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d58df9b3fbd9a23)]
    fn rust_9d58df9b3fbd9a23(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d58df9b3fbd9a23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d58df9b3fbd9a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D58DF9B3FBD9A23,
        GROUP_NAME,
        "count_rust_s_in_of_s_9d58df9b3fbd9a23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d58df9b3fbd9a23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d58df9b3fbd9a23)]
    fn reference_9d58df9b3fbd9a23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d58df9b3fbd9a23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51d58c8dea77a9cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51D58C8DEA77A9CD,
        GROUP_NAME,
        "count_javascript_s_s_s_in_51d58c8dea77a9cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51d58c8dea77a9cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51d58c8dea77a9cd)]
    fn native_51d58c8dea77a9cd(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51d58c8dea77a9cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51d58c8dea77a9cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51D58C8DEA77A9CD,
        GROUP_NAME,
        "count_rust_s_s_s_in_51d58c8dea77a9cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51d58c8dea77a9cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51d58c8dea77a9cd)]
    fn rust_51d58c8dea77a9cd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51d58c8dea77a9cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51d58c8dea77a9cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51D58C8DEA77A9CD,
        GROUP_NAME,
        "count_rust_s_s_s_in_51d58c8dea77a9cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51d58c8dea77a9cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51d58c8dea77a9cd)]
    fn reference_51d58c8dea77a9cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51d58c8dea77a9cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c52e481fc617fd4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C52E481FC617FD4D,
        GROUP_NAME,
        "count_javascript_ff_ix_es_ed_c52e481fc617fd4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c52e481fc617fd4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c52e481fc617fd4d)]
    fn native_c52e481fc617fd4d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c52e481fc617fd4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c52e481fc617fd4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C52E481FC617FD4D,
        GROUP_NAME,
        "count_rust_ff_ix_es_ed_c52e481fc617fd4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c52e481fc617fd4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c52e481fc617fd4d)]
    fn rust_c52e481fc617fd4d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c52e481fc617fd4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c52e481fc617fd4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C52E481FC617FD4D,
        GROUP_NAME,
        "count_rust_ff_ix_es_ed_c52e481fc617fd4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c52e481fc617fd4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c52e481fc617fd4d)]
    fn reference_c52e481fc617fd4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c52e481fc617fd4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30399da9897e4265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30399DA9897E4265,
        GROUP_NAME,
        "count_javascript_p_uppercase_letter_p_30399da9897e4265"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30399da9897e4265)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30399da9897e4265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30399da9897e4265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30399da9897e4265)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30399da9897e4265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30399da9897e4265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30399da9897e4265)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30399da9897e4265)]
    #[bench::space_run(args = (8usize), setup = setup_native_30399da9897e4265)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30399da9897e4265)]
    #[bench::alternating(args = (10usize), setup = setup_native_30399da9897e4265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30399da9897e4265)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30399da9897e4265)]
    fn native_30399da9897e4265(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30399da9897e4265"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30399da9897e4265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30399DA9897E4265,
        GROUP_NAME,
        "count_rust_p_uppercase_letter_p_30399da9897e4265"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30399da9897e4265)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30399da9897e4265)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30399da9897e4265)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30399da9897e4265)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30399da9897e4265)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30399da9897e4265)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30399da9897e4265)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30399da9897e4265)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30399da9897e4265)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30399da9897e4265)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30399da9897e4265)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30399da9897e4265)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30399da9897e4265)]
    fn rust_30399da9897e4265(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30399da9897e4265"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30399da9897e4265(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30399DA9897E4265,
        GROUP_NAME,
        "count_rust_p_uppercase_letter_p_30399da9897e4265"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30399da9897e4265)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30399da9897e4265)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30399da9897e4265)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30399da9897e4265)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30399da9897e4265)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30399da9897e4265)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30399da9897e4265)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30399da9897e4265)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30399da9897e4265)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30399da9897e4265)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30399da9897e4265)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30399da9897e4265)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30399da9897e4265)]
    fn reference_30399da9897e4265(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30399da9897e4265"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c19dd1a069a82283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C19DD1A069A82283,
        GROUP_NAME,
        "count_javascript_x_c19dd1a069a82283"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::space_run(args = (8usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::alternating(args = (10usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c19dd1a069a82283)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c19dd1a069a82283)]
    fn native_c19dd1a069a82283(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c19dd1a069a82283"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c19dd1a069a82283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C19DD1A069A82283, GROUP_NAME, "count_rust_x_c19dd1a069a82283")]
    #[bench::empty(args = (0usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c19dd1a069a82283)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c19dd1a069a82283)]
    fn rust_c19dd1a069a82283(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c19dd1a069a82283"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c19dd1a069a82283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C19DD1A069A82283,
        GROUP_NAME,
        "count_rust_x_c19dd1a069a82283"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c19dd1a069a82283)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c19dd1a069a82283)]
    fn reference_c19dd1a069a82283(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c19dd1a069a82283"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb7761b505881f31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB7761B505881F31,
        GROUP_NAME,
        "count_javascript_get_by_role_getbyrole_fb7761b505881f31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb7761b505881f31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb7761b505881f31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb7761b505881f31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb7761b505881f31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb7761b505881f31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb7761b505881f31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb7761b505881f31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb7761b505881f31)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb7761b505881f31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb7761b505881f31)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb7761b505881f31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb7761b505881f31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb7761b505881f31)]
    fn native_fb7761b505881f31(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb7761b505881f31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb7761b505881f31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB7761B505881F31,
        GROUP_NAME,
        "count_rust_get_by_role_getbyrole_fb7761b505881f31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb7761b505881f31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb7761b505881f31)]
    fn rust_fb7761b505881f31(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb7761b505881f31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb7761b505881f31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB7761B505881F31,
        GROUP_NAME,
        "count_rust_get_by_role_getbyrole_fb7761b505881f31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb7761b505881f31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb7761b505881f31)]
    fn reference_fb7761b505881f31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb7761b505881f31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8fcad9e60b718a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8FCAD9E60B718A0,
        GROUP_NAME,
        "count_javascript_edge_trident_d_e8fcad9e60b718a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8fcad9e60b718a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8fcad9e60b718a0)]
    fn native_e8fcad9e60b718a0(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8fcad9e60b718a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8fcad9e60b718a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8FCAD9E60B718A0,
        GROUP_NAME,
        "count_rust_edge_trident_d_e8fcad9e60b718a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8fcad9e60b718a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8fcad9e60b718a0)]
    fn rust_e8fcad9e60b718a0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8fcad9e60b718a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8fcad9e60b718a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8FCAD9E60B718A0,
        GROUP_NAME,
        "count_rust_edge_trident_d_e8fcad9e60b718a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8fcad9e60b718a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8fcad9e60b718a0)]
    fn reference_e8fcad9e60b718a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8fcad9e60b718a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ef2ca905e0e1a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EF2CA905E0E1A75,
        GROUP_NAME,
        "count_javascript_param_option_6ef2ca905e0e1a75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ef2ca905e0e1a75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ef2ca905e0e1a75)]
    fn native_6ef2ca905e0e1a75(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ef2ca905e0e1a75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ef2ca905e0e1a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EF2CA905E0E1A75,
        GROUP_NAME,
        "count_rust_param_option_6ef2ca905e0e1a75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ef2ca905e0e1a75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ef2ca905e0e1a75)]
    fn rust_6ef2ca905e0e1a75(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ef2ca905e0e1a75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ef2ca905e0e1a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EF2CA905E0E1A75,
        GROUP_NAME,
        "count_rust_param_option_6ef2ca905e0e1a75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ef2ca905e0e1a75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ef2ca905e0e1a75)]
    fn reference_6ef2ca905e0e1a75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ef2ca905e0e1a75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73d02f56e547d136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73D02F56E547D136,
        GROUP_NAME,
        "count_javascript_api_js_cdp_a_73d02f56e547d136"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73d02f56e547d136)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73d02f56e547d136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73d02f56e547d136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73d02f56e547d136)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73d02f56e547d136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73d02f56e547d136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73d02f56e547d136)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73d02f56e547d136)]
    #[bench::space_run(args = (8usize), setup = setup_native_73d02f56e547d136)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73d02f56e547d136)]
    #[bench::alternating(args = (10usize), setup = setup_native_73d02f56e547d136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73d02f56e547d136)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73d02f56e547d136)]
    fn native_73d02f56e547d136(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73d02f56e547d136"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73d02f56e547d136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73D02F56E547D136,
        GROUP_NAME,
        "count_rust_api_js_cdp_a_73d02f56e547d136"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73d02f56e547d136)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73d02f56e547d136)]
    fn rust_73d02f56e547d136(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73d02f56e547d136"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73d02f56e547d136(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73D02F56E547D136,
        GROUP_NAME,
        "count_rust_api_js_cdp_a_73d02f56e547d136"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73d02f56e547d136)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73d02f56e547d136)]
    fn reference_73d02f56e547d136(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73d02f56e547d136"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a32e3b4c2fc4d101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A32E3B4C2FC4D101,
        GROUP_NAME,
        "count_javascript_api_js_cdp_a_a32e3b4c2fc4d101"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::space_run(args = (8usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::alternating(args = (10usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a32e3b4c2fc4d101)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a32e3b4c2fc4d101)]
    fn native_a32e3b4c2fc4d101(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a32e3b4c2fc4d101"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a32e3b4c2fc4d101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A32E3B4C2FC4D101,
        GROUP_NAME,
        "count_rust_api_js_cdp_a_a32e3b4c2fc4d101"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a32e3b4c2fc4d101)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a32e3b4c2fc4d101)]
    fn rust_a32e3b4c2fc4d101(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a32e3b4c2fc4d101"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a32e3b4c2fc4d101(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A32E3B4C2FC4D101,
        GROUP_NAME,
        "count_rust_api_js_cdp_a_a32e3b4c2fc4d101"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a32e3b4c2fc4d101)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a32e3b4c2fc4d101)]
    fn reference_a32e3b4c2fc4d101(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a32e3b4c2fc4d101"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3343620aea1acd46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3343620AEA1ACD46,
        GROUP_NAME,
        "count_javascript_event_method_property_async_3343620aea1acd46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3343620aea1acd46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3343620aea1acd46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3343620aea1acd46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3343620aea1acd46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3343620aea1acd46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3343620aea1acd46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3343620aea1acd46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3343620aea1acd46)]
    #[bench::space_run(args = (8usize), setup = setup_native_3343620aea1acd46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3343620aea1acd46)]
    #[bench::alternating(args = (10usize), setup = setup_native_3343620aea1acd46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3343620aea1acd46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3343620aea1acd46)]
    fn native_3343620aea1acd46(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3343620aea1acd46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3343620aea1acd46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3343620AEA1ACD46,
        GROUP_NAME,
        "count_rust_event_method_property_async_3343620aea1acd46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3343620aea1acd46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3343620aea1acd46)]
    fn rust_3343620aea1acd46(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3343620aea1acd46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3343620aea1acd46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3343620AEA1ACD46,
        GROUP_NAME,
        "count_rust_event_method_property_async_3343620aea1acd46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3343620aea1acd46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3343620aea1acd46)]
    fn reference_3343620aea1acd46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3343620aea1acd46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b677cc29b58766bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B677CC29B58766BD,
        GROUP_NAME,
        "count_javascript_previousescape_decimalescape_b677cc29b58766bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b677cc29b58766bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b677cc29b58766bd)]
    fn native_b677cc29b58766bd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b677cc29b58766bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b677cc29b58766bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B677CC29B58766BD,
        GROUP_NAME,
        "count_rust_previousescape_decimalescape_b677cc29b58766bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b677cc29b58766bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b677cc29b58766bd)]
    fn rust_b677cc29b58766bd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b677cc29b58766bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b677cc29b58766bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B677CC29B58766BD,
        GROUP_NAME,
        "count_rust_previousescape_decimalescape_b677cc29b58766bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b677cc29b58766bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b677cc29b58766bd)]
    fn reference_b677cc29b58766bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b677cc29b58766bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27c2c971e20c5377(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27C2C971E20C5377,
        GROUP_NAME,
        "count_javascript_t_link_rel_s_27c2c971e20c5377"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::space_run(args = (8usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::alternating(args = (10usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27c2c971e20c5377)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27c2c971e20c5377)]
    fn native_27c2c971e20c5377(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27c2c971e20c5377"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27c2c971e20c5377(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27C2C971E20C5377,
        GROUP_NAME,
        "count_rust_t_link_rel_s_27c2c971e20c5377"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27c2c971e20c5377)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27c2c971e20c5377)]
    fn rust_27c2c971e20c5377(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27c2c971e20c5377"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27c2c971e20c5377(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27C2C971E20C5377,
        GROUP_NAME,
        "count_rust_t_link_rel_s_27c2c971e20c5377"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27c2c971e20c5377)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27c2c971e20c5377)]
    fn reference_27c2c971e20c5377(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27c2c971e20c5377"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b107745f90861e5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B107745F90861E5D,
        GROUP_NAME,
        "count_javascript_t_script_type_s_b107745f90861e5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b107745f90861e5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b107745f90861e5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b107745f90861e5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b107745f90861e5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b107745f90861e5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b107745f90861e5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b107745f90861e5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b107745f90861e5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b107745f90861e5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b107745f90861e5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b107745f90861e5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b107745f90861e5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b107745f90861e5d)]
    fn native_b107745f90861e5d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b107745f90861e5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b107745f90861e5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B107745F90861E5D,
        GROUP_NAME,
        "count_rust_t_script_type_s_b107745f90861e5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b107745f90861e5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b107745f90861e5d)]
    fn rust_b107745f90861e5d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b107745f90861e5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b107745f90861e5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B107745F90861E5D,
        GROUP_NAME,
        "count_rust_t_script_type_s_b107745f90861e5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b107745f90861e5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b107745f90861e5d)]
    fn reference_b107745f90861e5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b107745f90861e5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c1a8fbd084d7a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C1A8FBD084D7A75,
        GROUP_NAME,
        "count_javascript_t_script_type_s_7c1a8fbd084d7a75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c1a8fbd084d7a75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c1a8fbd084d7a75)]
    fn native_7c1a8fbd084d7a75(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c1a8fbd084d7a75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c1a8fbd084d7a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C1A8FBD084D7A75,
        GROUP_NAME,
        "count_rust_t_script_type_s_7c1a8fbd084d7a75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c1a8fbd084d7a75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c1a8fbd084d7a75)]
    fn rust_7c1a8fbd084d7a75(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c1a8fbd084d7a75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c1a8fbd084d7a75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C1A8FBD084D7A75,
        GROUP_NAME,
        "count_rust_t_script_type_s_7c1a8fbd084d7a75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c1a8fbd084d7a75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c1a8fbd084d7a75)]
    fn reference_7c1a8fbd084d7a75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c1a8fbd084d7a75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98d4a666d1bcc499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98D4A666D1BCC499,
        GROUP_NAME,
        "count_javascript_s_s_s_98d4a666d1bcc499"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::space_run(args = (8usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::alternating(args = (10usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98d4a666d1bcc499)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98d4a666d1bcc499)]
    fn native_98d4a666d1bcc499(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98d4a666d1bcc499"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98d4a666d1bcc499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_98D4A666D1BCC499, GROUP_NAME, "count_rust_s_s_s_98d4a666d1bcc499")]
    #[bench::empty(args = (0usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98d4a666d1bcc499)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98d4a666d1bcc499)]
    fn rust_98d4a666d1bcc499(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98d4a666d1bcc499"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98d4a666d1bcc499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98D4A666D1BCC499,
        GROUP_NAME,
        "count_rust_s_s_s_98d4a666d1bcc499"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98d4a666d1bcc499)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98d4a666d1bcc499)]
    fn reference_98d4a666d1bcc499(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98d4a666d1bcc499"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10a0961f84698fc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10A0961F84698FC6,
        GROUP_NAME,
        "count_javascript_s_at_d_d_10a0961f84698fc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10a0961f84698fc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10a0961f84698fc6)]
    fn native_10a0961f84698fc6(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10a0961f84698fc6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10a0961f84698fc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10A0961F84698FC6,
        GROUP_NAME,
        "count_rust_s_at_d_d_10a0961f84698fc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10a0961f84698fc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10a0961f84698fc6)]
    fn rust_10a0961f84698fc6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10a0961f84698fc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10a0961f84698fc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10A0961F84698FC6,
        GROUP_NAME,
        "count_rust_s_at_d_d_10a0961f84698fc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10a0961f84698fc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10a0961f84698fc6)]
    fn reference_10a0961f84698fc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10a0961f84698fc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26323c1bf7527689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26323C1BF7527689,
        GROUP_NAME,
        "count_javascript_s_experimental_package_map_26323c1bf7527689"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26323c1bf7527689)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26323c1bf7527689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26323c1bf7527689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26323c1bf7527689)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26323c1bf7527689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26323c1bf7527689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26323c1bf7527689)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26323c1bf7527689)]
    #[bench::space_run(args = (8usize), setup = setup_native_26323c1bf7527689)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26323c1bf7527689)]
    #[bench::alternating(args = (10usize), setup = setup_native_26323c1bf7527689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26323c1bf7527689)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26323c1bf7527689)]
    fn native_26323c1bf7527689(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26323c1bf7527689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26323c1bf7527689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26323C1BF7527689,
        GROUP_NAME,
        "count_rust_s_experimental_package_map_26323c1bf7527689"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26323c1bf7527689)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26323c1bf7527689)]
    fn rust_26323c1bf7527689(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26323c1bf7527689"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26323c1bf7527689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26323C1BF7527689,
        GROUP_NAME,
        "count_rust_s_experimental_package_map_26323c1bf7527689"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26323c1bf7527689)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26323c1bf7527689)]
    fn reference_26323c1bf7527689(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26323c1bf7527689"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c80de4fc98fa15db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C80DE4FC98FA15DB,
        GROUP_NAME,
        "count_javascript_d_d_ee_d_c80de4fc98fa15db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::space_run(args = (8usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::alternating(args = (10usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c80de4fc98fa15db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c80de4fc98fa15db)]
    fn native_c80de4fc98fa15db(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c80de4fc98fa15db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c80de4fc98fa15db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C80DE4FC98FA15DB,
        GROUP_NAME,
        "count_rust_d_d_ee_d_c80de4fc98fa15db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c80de4fc98fa15db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c80de4fc98fa15db)]
    fn rust_c80de4fc98fa15db(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c80de4fc98fa15db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c80de4fc98fa15db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C80DE4FC98FA15DB,
        GROUP_NAME,
        "count_rust_d_d_ee_d_c80de4fc98fa15db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c80de4fc98fa15db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c80de4fc98fa15db)]
    fn reference_c80de4fc98fa15db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c80de4fc98fa15db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6312ddf1d668650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6312DDF1D668650,
        GROUP_NAME,
        "count_javascript_file_a_za_z_f6312ddf1d668650"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6312ddf1d668650)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6312ddf1d668650)]
    fn native_f6312ddf1d668650(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6312ddf1d668650"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6312ddf1d668650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6312DDF1D668650,
        GROUP_NAME,
        "count_rust_file_a_za_z_f6312ddf1d668650"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6312ddf1d668650)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6312ddf1d668650)]
    fn rust_f6312ddf1d668650(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6312ddf1d668650"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6312ddf1d668650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6312DDF1D668650,
        GROUP_NAME,
        "count_rust_file_a_za_z_f6312ddf1d668650"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6312ddf1d668650)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6312ddf1d668650)]
    fn reference_f6312ddf1d668650(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6312ddf1d668650"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32990b83de4f2da9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32990B83DE4F2DA9,
        GROUP_NAME,
        "count_javascript_https_ftp_w_w_32990b83de4f2da9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::space_run(args = (8usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::alternating(args = (10usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32990b83de4f2da9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32990b83de4f2da9)]
    fn native_32990b83de4f2da9(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32990b83de4f2da9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32990b83de4f2da9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32990B83DE4F2DA9,
        GROUP_NAME,
        "count_rust_https_ftp_w_w_32990b83de4f2da9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32990b83de4f2da9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32990b83de4f2da9)]
    fn rust_32990b83de4f2da9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32990b83de4f2da9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32990b83de4f2da9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32990B83DE4F2DA9,
        GROUP_NAME,
        "count_rust_https_ftp_w_w_32990b83de4f2da9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32990b83de4f2da9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32990b83de4f2da9)]
    fn reference_32990b83de4f2da9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32990b83de4f2da9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecd238d4bb263959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECD238D4BB263959,
        GROUP_NAME,
        "count_javascript_src_chunks_d_d_ecd238d4bb263959"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecd238d4bb263959)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecd238d4bb263959)]
    fn native_ecd238d4bb263959(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecd238d4bb263959"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecd238d4bb263959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECD238D4BB263959,
        GROUP_NAME,
        "count_rust_src_chunks_d_d_ecd238d4bb263959"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecd238d4bb263959)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecd238d4bb263959)]
    fn rust_ecd238d4bb263959(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecd238d4bb263959"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecd238d4bb263959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECD238D4BB263959,
        GROUP_NAME,
        "count_rust_src_chunks_d_d_ecd238d4bb263959"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecd238d4bb263959)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecd238d4bb263959)]
    fn reference_ecd238d4bb263959(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecd238d4bb263959"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9b0efd5dedf2db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9B0EFD5DEDF2DB1,
        GROUP_NAME,
        "count_javascript_pattern_d9b0efd5dedf2db1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9b0efd5dedf2db1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9b0efd5dedf2db1)]
    fn native_d9b0efd5dedf2db1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9b0efd5dedf2db1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9b0efd5dedf2db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9B0EFD5DEDF2DB1,
        GROUP_NAME,
        "count_rust_pattern_d9b0efd5dedf2db1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9b0efd5dedf2db1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9b0efd5dedf2db1)]
    fn rust_d9b0efd5dedf2db1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9b0efd5dedf2db1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9b0efd5dedf2db1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9B0EFD5DEDF2DB1,
        GROUP_NAME,
        "count_rust_pattern_d9b0efd5dedf2db1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9b0efd5dedf2db1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9b0efd5dedf2db1)]
    fn reference_d9b0efd5dedf2db1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9b0efd5dedf2db1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec12579f7bfe6ee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC12579F7BFE6EE4,
        GROUP_NAME,
        "count_javascript_0_9a_f_1_ec12579f7bfe6ee4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec12579f7bfe6ee4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec12579f7bfe6ee4)]
    fn native_ec12579f7bfe6ee4(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec12579f7bfe6ee4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec12579f7bfe6ee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC12579F7BFE6EE4,
        GROUP_NAME,
        "count_rust_0_9a_f_1_ec12579f7bfe6ee4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec12579f7bfe6ee4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec12579f7bfe6ee4)]
    fn rust_ec12579f7bfe6ee4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec12579f7bfe6ee4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec12579f7bfe6ee4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC12579F7BFE6EE4,
        GROUP_NAME,
        "count_rust_0_9a_f_1_ec12579f7bfe6ee4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec12579f7bfe6ee4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec12579f7bfe6ee4)]
    fn reference_ec12579f7bfe6ee4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec12579f7bfe6ee4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7958401f9f912d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7958401F9F912D06,
        GROUP_NAME,
        "count_javascript_da_fa_f_1_7958401f9f912d06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7958401f9f912d06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7958401f9f912d06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7958401f9f912d06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7958401f9f912d06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7958401f9f912d06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7958401f9f912d06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7958401f9f912d06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7958401f9f912d06)]
    #[bench::space_run(args = (8usize), setup = setup_native_7958401f9f912d06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7958401f9f912d06)]
    #[bench::alternating(args = (10usize), setup = setup_native_7958401f9f912d06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7958401f9f912d06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7958401f9f912d06)]
    fn native_7958401f9f912d06(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7958401f9f912d06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7958401f9f912d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7958401F9F912D06,
        GROUP_NAME,
        "count_rust_da_fa_f_1_7958401f9f912d06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7958401f9f912d06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7958401f9f912d06)]
    fn rust_7958401f9f912d06(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7958401f9f912d06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7958401f9f912d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7958401F9F912D06,
        GROUP_NAME,
        "count_rust_da_fa_f_1_7958401f9f912d06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7958401f9f912d06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7958401f9f912d06)]
    fn reference_7958401f9f912d06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7958401f9f912d06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb671bdc6f3a9220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB671BDC6F3A9220,
        GROUP_NAME,
        "count_javascript_es_6_d_4_bb671bdc6f3a9220"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb671bdc6f3a9220)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb671bdc6f3a9220)]
    fn native_bb671bdc6f3a9220(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb671bdc6f3a9220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb671bdc6f3a9220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB671BDC6F3A9220,
        GROUP_NAME,
        "count_rust_es_6_d_4_bb671bdc6f3a9220"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb671bdc6f3a9220)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb671bdc6f3a9220)]
    fn rust_bb671bdc6f3a9220(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb671bdc6f3a9220"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb671bdc6f3a9220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB671BDC6F3A9220,
        GROUP_NAME,
        "count_rust_es_6_d_4_bb671bdc6f3a9220"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb671bdc6f3a9220)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb671bdc6f3a9220)]
    fn reference_bb671bdc6f3a9220(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb671bdc6f3a9220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3fe35432adc6817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3FE35432ADC6817,
        GROUP_NAME,
        "count_rust_getby_placeholder_alt_title_a3fe35432adc6817"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3fe35432adc6817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3fe35432adc6817)]
    fn rust_a3fe35432adc6817(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3fe35432adc6817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3fe35432adc6817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3FE35432ADC6817,
        GROUP_NAME,
        "count_rust_getby_placeholder_alt_title_a3fe35432adc6817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3fe35432adc6817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3fe35432adc6817)]
    fn reference_a3fe35432adc6817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3fe35432adc6817"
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
                criterion::BenchmarkId::new(NATIVE_27087F24D14DE9BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27087f24d14de9ba(regime);
                    bencher.iter(|| native_27087f24d14de9ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27087F24D14DE9BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27087f24d14de9ba(regime);
                    bencher.iter(|| rust_27087f24d14de9ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27087F24D14DE9BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27087f24d14de9ba(regime);
                    bencher.iter(|| reference_27087f24d14de9ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9F9CA059D1710D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9f9ca059d1710d6(regime);
                    bencher.iter(|| native_b9f9ca059d1710d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9F9CA059D1710D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9f9ca059d1710d6(regime);
                    bencher.iter(|| rust_b9f9ca059d1710d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9F9CA059D1710D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9f9ca059d1710d6(regime);
                    bencher.iter(|| reference_b9f9ca059d1710d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5B4A8879BCA5718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5b4a8879bca5718(regime);
                    bencher.iter(|| native_a5b4a8879bca5718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5B4A8879BCA5718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5b4a8879bca5718(regime);
                    bencher.iter(|| rust_a5b4a8879bca5718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5B4A8879BCA5718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5b4a8879bca5718(regime);
                    bencher.iter(|| reference_a5b4a8879bca5718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8219FD31F5009EE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8219fd31f5009ee2(regime);
                    bencher.iter(|| native_8219fd31f5009ee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8219FD31F5009EE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8219fd31f5009ee2(regime);
                    bencher.iter(|| rust_8219fd31f5009ee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8219FD31F5009EE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8219fd31f5009ee2(regime);
                    bencher.iter(|| reference_8219fd31f5009ee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68875C1B79B62C5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68875c1b79b62c5e(regime);
                    bencher.iter(|| native_68875c1b79b62c5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68875C1B79B62C5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68875c1b79b62c5e(regime);
                    bencher.iter(|| rust_68875c1b79b62c5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68875C1B79B62C5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68875c1b79b62c5e(regime);
                    bencher.iter(|| reference_68875c1b79b62c5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D58DF9B3FBD9A23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d58df9b3fbd9a23(regime);
                    bencher.iter(|| native_9d58df9b3fbd9a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D58DF9B3FBD9A23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d58df9b3fbd9a23(regime);
                    bencher.iter(|| rust_9d58df9b3fbd9a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D58DF9B3FBD9A23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d58df9b3fbd9a23(regime);
                    bencher.iter(|| reference_9d58df9b3fbd9a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51D58C8DEA77A9CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51d58c8dea77a9cd(regime);
                    bencher.iter(|| native_51d58c8dea77a9cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51D58C8DEA77A9CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51d58c8dea77a9cd(regime);
                    bencher.iter(|| rust_51d58c8dea77a9cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51D58C8DEA77A9CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51d58c8dea77a9cd(regime);
                    bencher.iter(|| reference_51d58c8dea77a9cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C52E481FC617FD4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c52e481fc617fd4d(regime);
                    bencher.iter(|| native_c52e481fc617fd4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C52E481FC617FD4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c52e481fc617fd4d(regime);
                    bencher.iter(|| rust_c52e481fc617fd4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C52E481FC617FD4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c52e481fc617fd4d(regime);
                    bencher.iter(|| reference_c52e481fc617fd4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30399DA9897E4265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30399da9897e4265(regime);
                    bencher.iter(|| native_30399da9897e4265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30399DA9897E4265.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30399da9897e4265(regime);
                    bencher.iter(|| rust_30399da9897e4265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30399DA9897E4265.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30399da9897e4265(regime);
                    bencher.iter(|| reference_30399da9897e4265(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C19DD1A069A82283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c19dd1a069a82283(regime);
                    bencher.iter(|| native_c19dd1a069a82283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C19DD1A069A82283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c19dd1a069a82283(regime);
                    bencher.iter(|| rust_c19dd1a069a82283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C19DD1A069A82283.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c19dd1a069a82283(regime);
                    bencher.iter(|| reference_c19dd1a069a82283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB7761B505881F31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb7761b505881f31(regime);
                    bencher.iter(|| native_fb7761b505881f31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB7761B505881F31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb7761b505881f31(regime);
                    bencher.iter(|| rust_fb7761b505881f31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB7761B505881F31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb7761b505881f31(regime);
                    bencher.iter(|| reference_fb7761b505881f31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8FCAD9E60B718A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8fcad9e60b718a0(regime);
                    bencher.iter(|| native_e8fcad9e60b718a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8FCAD9E60B718A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8fcad9e60b718a0(regime);
                    bencher.iter(|| rust_e8fcad9e60b718a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8FCAD9E60B718A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8fcad9e60b718a0(regime);
                    bencher.iter(|| reference_e8fcad9e60b718a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EF2CA905E0E1A75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ef2ca905e0e1a75(regime);
                    bencher.iter(|| native_6ef2ca905e0e1a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EF2CA905E0E1A75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ef2ca905e0e1a75(regime);
                    bencher.iter(|| rust_6ef2ca905e0e1a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EF2CA905E0E1A75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ef2ca905e0e1a75(regime);
                    bencher.iter(|| reference_6ef2ca905e0e1a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73D02F56E547D136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73d02f56e547d136(regime);
                    bencher.iter(|| native_73d02f56e547d136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73D02F56E547D136.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73d02f56e547d136(regime);
                    bencher.iter(|| rust_73d02f56e547d136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73D02F56E547D136.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73d02f56e547d136(regime);
                    bencher.iter(|| reference_73d02f56e547d136(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A32E3B4C2FC4D101.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a32e3b4c2fc4d101(regime);
                    bencher.iter(|| native_a32e3b4c2fc4d101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A32E3B4C2FC4D101.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a32e3b4c2fc4d101(regime);
                    bencher.iter(|| rust_a32e3b4c2fc4d101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A32E3B4C2FC4D101.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a32e3b4c2fc4d101(regime);
                    bencher.iter(|| reference_a32e3b4c2fc4d101(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3343620AEA1ACD46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3343620aea1acd46(regime);
                    bencher.iter(|| native_3343620aea1acd46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3343620AEA1ACD46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3343620aea1acd46(regime);
                    bencher.iter(|| rust_3343620aea1acd46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3343620AEA1ACD46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3343620aea1acd46(regime);
                    bencher.iter(|| reference_3343620aea1acd46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B677CC29B58766BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b677cc29b58766bd(regime);
                    bencher.iter(|| native_b677cc29b58766bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B677CC29B58766BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b677cc29b58766bd(regime);
                    bencher.iter(|| rust_b677cc29b58766bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B677CC29B58766BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b677cc29b58766bd(regime);
                    bencher.iter(|| reference_b677cc29b58766bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27C2C971E20C5377.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27c2c971e20c5377(regime);
                    bencher.iter(|| native_27c2c971e20c5377(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27C2C971E20C5377.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27c2c971e20c5377(regime);
                    bencher.iter(|| rust_27c2c971e20c5377(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27C2C971E20C5377.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27c2c971e20c5377(regime);
                    bencher.iter(|| reference_27c2c971e20c5377(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B107745F90861E5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b107745f90861e5d(regime);
                    bencher.iter(|| native_b107745f90861e5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B107745F90861E5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b107745f90861e5d(regime);
                    bencher.iter(|| rust_b107745f90861e5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B107745F90861E5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b107745f90861e5d(regime);
                    bencher.iter(|| reference_b107745f90861e5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C1A8FBD084D7A75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c1a8fbd084d7a75(regime);
                    bencher.iter(|| native_7c1a8fbd084d7a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C1A8FBD084D7A75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c1a8fbd084d7a75(regime);
                    bencher.iter(|| rust_7c1a8fbd084d7a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C1A8FBD084D7A75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c1a8fbd084d7a75(regime);
                    bencher.iter(|| reference_7c1a8fbd084d7a75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98D4A666D1BCC499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98d4a666d1bcc499(regime);
                    bencher.iter(|| native_98d4a666d1bcc499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98D4A666D1BCC499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98d4a666d1bcc499(regime);
                    bencher.iter(|| rust_98d4a666d1bcc499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98D4A666D1BCC499.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98d4a666d1bcc499(regime);
                    bencher.iter(|| reference_98d4a666d1bcc499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10A0961F84698FC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10a0961f84698fc6(regime);
                    bencher.iter(|| native_10a0961f84698fc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10A0961F84698FC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10a0961f84698fc6(regime);
                    bencher.iter(|| rust_10a0961f84698fc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10A0961F84698FC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10a0961f84698fc6(regime);
                    bencher.iter(|| reference_10a0961f84698fc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26323C1BF7527689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26323c1bf7527689(regime);
                    bencher.iter(|| native_26323c1bf7527689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26323C1BF7527689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26323c1bf7527689(regime);
                    bencher.iter(|| rust_26323c1bf7527689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26323C1BF7527689.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26323c1bf7527689(regime);
                    bencher.iter(|| reference_26323c1bf7527689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C80DE4FC98FA15DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c80de4fc98fa15db(regime);
                    bencher.iter(|| native_c80de4fc98fa15db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C80DE4FC98FA15DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c80de4fc98fa15db(regime);
                    bencher.iter(|| rust_c80de4fc98fa15db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C80DE4FC98FA15DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c80de4fc98fa15db(regime);
                    bencher.iter(|| reference_c80de4fc98fa15db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6312DDF1D668650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6312ddf1d668650(regime);
                    bencher.iter(|| native_f6312ddf1d668650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6312DDF1D668650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6312ddf1d668650(regime);
                    bencher.iter(|| rust_f6312ddf1d668650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6312DDF1D668650.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6312ddf1d668650(regime);
                    bencher.iter(|| reference_f6312ddf1d668650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32990B83DE4F2DA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32990b83de4f2da9(regime);
                    bencher.iter(|| native_32990b83de4f2da9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32990B83DE4F2DA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32990b83de4f2da9(regime);
                    bencher.iter(|| rust_32990b83de4f2da9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32990B83DE4F2DA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32990b83de4f2da9(regime);
                    bencher.iter(|| reference_32990b83de4f2da9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECD238D4BB263959.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecd238d4bb263959(regime);
                    bencher.iter(|| native_ecd238d4bb263959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECD238D4BB263959.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecd238d4bb263959(regime);
                    bencher.iter(|| rust_ecd238d4bb263959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECD238D4BB263959.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecd238d4bb263959(regime);
                    bencher.iter(|| reference_ecd238d4bb263959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9B0EFD5DEDF2DB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9b0efd5dedf2db1(regime);
                    bencher.iter(|| native_d9b0efd5dedf2db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9B0EFD5DEDF2DB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9b0efd5dedf2db1(regime);
                    bencher.iter(|| rust_d9b0efd5dedf2db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9B0EFD5DEDF2DB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9b0efd5dedf2db1(regime);
                    bencher.iter(|| reference_d9b0efd5dedf2db1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC12579F7BFE6EE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec12579f7bfe6ee4(regime);
                    bencher.iter(|| native_ec12579f7bfe6ee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC12579F7BFE6EE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec12579f7bfe6ee4(regime);
                    bencher.iter(|| rust_ec12579f7bfe6ee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC12579F7BFE6EE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec12579f7bfe6ee4(regime);
                    bencher.iter(|| reference_ec12579f7bfe6ee4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7958401F9F912D06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7958401f9f912d06(regime);
                    bencher.iter(|| native_7958401f9f912d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7958401F9F912D06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7958401f9f912d06(regime);
                    bencher.iter(|| rust_7958401f9f912d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7958401F9F912D06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7958401f9f912d06(regime);
                    bencher.iter(|| reference_7958401f9f912d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB671BDC6F3A9220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb671bdc6f3a9220(regime);
                    bencher.iter(|| native_bb671bdc6f3a9220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB671BDC6F3A9220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb671bdc6f3a9220(regime);
                    bencher.iter(|| rust_bb671bdc6f3a9220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB671BDC6F3A9220.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb671bdc6f3a9220(regime);
                    bencher.iter(|| reference_bb671bdc6f3a9220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3FE35432ADC6817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3fe35432adc6817(regime);
                    bencher.iter(|| rust_a3fe35432adc6817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3FE35432ADC6817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3fe35432adc6817(regime);
                    bencher.iter(|| reference_a3fe35432adc6817(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_27087F24D14DE9BA , RUST_27087F24D14DE9BA , REFERENCE_27087F24D14DE9BA , NATIVE_B9F9CA059D1710D6 , RUST_B9F9CA059D1710D6 , REFERENCE_B9F9CA059D1710D6 , NATIVE_A5B4A8879BCA5718 , RUST_A5B4A8879BCA5718 , REFERENCE_A5B4A8879BCA5718 , NATIVE_8219FD31F5009EE2 , RUST_8219FD31F5009EE2 , REFERENCE_8219FD31F5009EE2 , NATIVE_68875C1B79B62C5E , RUST_68875C1B79B62C5E , REFERENCE_68875C1B79B62C5E , NATIVE_9D58DF9B3FBD9A23 , RUST_9D58DF9B3FBD9A23 , REFERENCE_9D58DF9B3FBD9A23 , NATIVE_51D58C8DEA77A9CD , RUST_51D58C8DEA77A9CD , REFERENCE_51D58C8DEA77A9CD , NATIVE_C52E481FC617FD4D , RUST_C52E481FC617FD4D , REFERENCE_C52E481FC617FD4D , NATIVE_30399DA9897E4265 , RUST_30399DA9897E4265 , REFERENCE_30399DA9897E4265 , NATIVE_C19DD1A069A82283 , RUST_C19DD1A069A82283 , REFERENCE_C19DD1A069A82283 , NATIVE_FB7761B505881F31 , RUST_FB7761B505881F31 , REFERENCE_FB7761B505881F31 , NATIVE_E8FCAD9E60B718A0 , RUST_E8FCAD9E60B718A0 , REFERENCE_E8FCAD9E60B718A0 , NATIVE_6EF2CA905E0E1A75 , RUST_6EF2CA905E0E1A75 , REFERENCE_6EF2CA905E0E1A75 , NATIVE_73D02F56E547D136 , RUST_73D02F56E547D136 , REFERENCE_73D02F56E547D136 , NATIVE_A32E3B4C2FC4D101 , RUST_A32E3B4C2FC4D101 , REFERENCE_A32E3B4C2FC4D101 , NATIVE_3343620AEA1ACD46 , RUST_3343620AEA1ACD46 , REFERENCE_3343620AEA1ACD46 , NATIVE_B677CC29B58766BD , RUST_B677CC29B58766BD , REFERENCE_B677CC29B58766BD , NATIVE_27C2C971E20C5377 , RUST_27C2C971E20C5377 , REFERENCE_27C2C971E20C5377 , NATIVE_B107745F90861E5D , RUST_B107745F90861E5D , REFERENCE_B107745F90861E5D , NATIVE_7C1A8FBD084D7A75 , RUST_7C1A8FBD084D7A75 , REFERENCE_7C1A8FBD084D7A75 , NATIVE_98D4A666D1BCC499 , RUST_98D4A666D1BCC499 , REFERENCE_98D4A666D1BCC499 , NATIVE_10A0961F84698FC6 , RUST_10A0961F84698FC6 , REFERENCE_10A0961F84698FC6 , NATIVE_26323C1BF7527689 , RUST_26323C1BF7527689 , REFERENCE_26323C1BF7527689 , NATIVE_C80DE4FC98FA15DB , RUST_C80DE4FC98FA15DB , REFERENCE_C80DE4FC98FA15DB , NATIVE_F6312DDF1D668650 , RUST_F6312DDF1D668650 , REFERENCE_F6312DDF1D668650 , NATIVE_32990B83DE4F2DA9 , RUST_32990B83DE4F2DA9 , REFERENCE_32990B83DE4F2DA9 , NATIVE_ECD238D4BB263959 , RUST_ECD238D4BB263959 , REFERENCE_ECD238D4BB263959 , NATIVE_D9B0EFD5DEDF2DB1 , RUST_D9B0EFD5DEDF2DB1 , REFERENCE_D9B0EFD5DEDF2DB1 , NATIVE_EC12579F7BFE6EE4 , RUST_EC12579F7BFE6EE4 , REFERENCE_EC12579F7BFE6EE4 , NATIVE_7958401F9F912D06 , RUST_7958401F9F912D06 , REFERENCE_7958401F9F912D06 , NATIVE_BB671BDC6F3A9220 , RUST_BB671BDC6F3A9220 , REFERENCE_BB671BDC6F3A9220 , RUST_A3FE35432ADC6817 , REFERENCE_A3FE35432ADC6817] , } , } ,);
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
