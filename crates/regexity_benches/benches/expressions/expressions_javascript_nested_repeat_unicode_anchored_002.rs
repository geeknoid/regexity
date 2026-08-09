//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^\\s*(?:([+-]?)\\s*(\\d*)[nN]\\s*(?:([+-])\\s*(\\d+))?|([+-]?)\\s*(\\d+))\\s*$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^\\s*(?:([+-]?)\\s*(\\d*)[nN]\\s*(?:([+-])\\s*(\\d+))?|([+-]?)\\s*(\\d+))\\s*$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\s*(?:async\\s*)?(?:\\([^)]*?\\)|[\\w$_]+)\\s*(?::[^=]+)?=>|^\\s*(?:async\\s+)?function(?:\\s+[\\w$]+)?\\s*\\(",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\s*(?:async\\s*)?(?:\\([^)]*?\\)|[\\w$_]+)\\s*(?::[^=]+)?=>|^\\s*(?:async\\s+)?function(?:\\s+[\\w$]+)?\\s*\\(",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^ *(([A-Za-z0-9][A-Za-z0-9!#$&^_-]{0,126})\\/([A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126})) *(?:;.*)?$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^ *(([A-Za-z0-9][A-Za-z0-9!#$&^_-]{0,126})\\/([A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126})) *(?:;.*)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:\\s|\\/\\*[\\s\\S]*?\\*\\/)*",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(?:\\s|\\/\\*[\\s\\S]*?\\*\\/)*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:[^()]|\\((?:[^()]|\\((?:[^()]|\\([^()]*\\))*\\))*\\))*$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?:[^()]|\\((?:[^()]|\\((?:[^()]|\\([^()]*\\))*\\))*\\))*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^((HTML|SVG)\\w*)?Element$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^((HTML|SVG)\\w*)?Element$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^([a-z][a-z\\d+\\-.]*:)?\\/\\/",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([a-z][a-z\\d+\\-.]*:)?\\/\\/", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([^/]+-)?[a-f0-9]+$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([^/]+-)?[a-f0-9]+$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^([^,;/]+\\/[^,;/]+)?((?:;[^,;=]+=[^,;]+)*)(;base64)?,([\\s\\S]*)$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^([^,;/]+\\/[^,;/]+)?((?:;[^,;=]+=[^,;]+)*)(;base64)?,([\\s\\S]*)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(.*!)?([^!]*)$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(.*!)?([^!]*)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:((?:[A-Z]:)?[/\\\\].*?))?(?::(.+?))?$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?:((?:[A-Z]:)?[/\\\\].*?))?(?::(.+?))?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\w\\(\\w+\\):\\s*)?[A-Z]",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(\\w\\(\\w+\\):\\s*)?[A-Z]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(\\w\\(\\w+\\):\\s*)?\\w+s",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(\\w\\(\\w+\\):\\s*)?\\w+s", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(f\\d+)?e\\d+$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(f\\d+)?e\\d+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(@[^/]+\\/)?", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(@[^/]+\\/)?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(@[^/]+\\/)?\\.", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(@[^/]+\\/)?\\.", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(https?:)?\\/\\/[^/?#]+", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(https?:)?\\/\\/[^/?#]+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^([^-+]+)?(?:-([^+]+))?(?:\\+(.+))?$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^([^-+]+)?(?:-([^+]+))?(?:\\+(.+))?$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(revert: )?(feat|fix|docs|dx|style|refactor|perf|test|workflow|build|ci|chore|types|wip|release)(\\(.+\\))?: .{1,50}",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(revert: )?(feat|fix|docs|dx|style|refactor|perf|test|workflow|build|ci|chore|types|wip|release)(\\(.+\\))?: .{1,50}",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(async-)?node((\\d+)(?:\\.(\\d+))?)?$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(async-)?node((\\d+)(?:\\.(\\d+))?)?$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:(?<cacheKey>(?<cacheVersion>[0-9]+)(?<cacheSpec>.*))\\/)?(?<hash>.*)$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:(?<cacheKey>(?<cacheVersion>[0-9]+)(?<cacheSpec>.*))\\/)?(?<hash>.*)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(?:\\w+\\s*:\\s*)?\\{", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(?:\\w+\\s*:\\s*)?\\{", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:[_\\p{L}][_0-9\\p{L}]*)?\\(.*\\)$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:[_\\p{L}][_0-9\\p{L}]*)?\\(.*\\)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:@([^/]+?)\\/)?([^@/]+?)(?:@(.+))?$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?:@([^/]+?)\\/)?([^@/]+?)(?:@(.+))?$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:@([^/]+?)\\/)?([^@/]+?)(?:@(.+))$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?:@([^/]+?)\\/)?([^@/]+?)(?:@(.+))$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:@([^/]+?)\\/)?([^@/]+)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(?:@([^/]+?)\\/)?([^@/]+)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:partial\\s+)?interface(?:\\s+mixin)?\\s+(\\w+)[^{;]*\\{",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?:partial\\s+)?interface(?:\\s+mixin)?\\s+(\\w+)[^{;]*\\{",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:@[^\\\\/]+[\\\\/])?[^\\\\/]+",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(?:@[^\\\\/]+[\\\\/])?[^\\\\/]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(?:@[^/]+\\/)?astro-", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(?:@[^/]+\\/)?astro-", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:-\\w+-)?animation-name$",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(?:-\\w+-)?animation-name$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(?:-\\w+-)?animation$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(?:-\\w+-)?animation$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(?:-\\w+-)?image-set$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(?:-\\w+-)?image-set$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12053usize,
        id: "785d81916c820872",
        pattern: "^\\s*(?:([+-]?)\\s*(\\d*)[nN]\\s*(?:([+-])\\s*(\\d+))?|([+-]?)\\s*(\\d+))\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 12059usize,
        id: "5d300f67ad0bcdf1",
        pattern: "^\\s*(?:async\\s*)?(?:\\([^)]*?\\)|[\\w$_]+)\\s*(?::[^=]+)?=>|^\\s*(?:async\\s+)?function(?:\\s+[\\w$]+)?\\s*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
        index: 8587usize,
        id: "99a3c968aeb7712e",
        pattern: "^ *(([A-Za-z0-9][A-Za-z0-9!#$&^_-]{0,126})\\/([A-Za-z0-9][A-Za-z0-9!#$&^_.+-]{0,126})) *(?:;.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/mimeTypes.js",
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
        index: 9225usize,
        id: "06cb63288b9101e9",
        pattern: "^(?:\\s|\\/\\*[\\s\\S]*?\\*\\/)*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 9148usize,
        id: "2cc39ab3169baef4",
        pattern: "^(?:[^()]|\\((?:[^()]|\\((?:[^()]|\\([^()]*\\))*\\))*\\))*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 8794usize,
        id: "29cd4c0beeb7e0ea",
        pattern: "^((HTML|SVG)\\w*)?Element$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/pretty-format/src/plugins/DOMElement.ts",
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
        index: 9872usize,
        id: "5ffc50b33a5b2cb3",
        pattern: "^([a-z][a-z\\d+\\-.]*:)?\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/isAbsoluteURL.js",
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
        index: 9776usize,
        id: "610e8b1b3098bbbb",
        pattern: "^([^/]+-)?[a-f0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 9768usize,
        id: "cd5856a7e15b4905",
        pattern: "^([^,;/]+\\/[^,;/]+)?((?:;[^,;=]+=[^,;]+)*)(;base64)?,([\\s\\S]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/fromDataURI.js",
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
        index: 8838usize,
        id: "e524f169a08ddaa4",
        pattern: "^(.*!)?([^!]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 9013usize,
        id: "4bc683abd7916f84",
        pattern: "^(?:((?:[A-Z]:)?[/\\\\].*?))?(?::(.+?))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/browserslistTargetHandler.js",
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
        index: 10088usize,
        id: "d29051120a0eb79a",
        pattern: "^(\\w\\(\\w+\\):\\s*)?[A-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-stage/sources/stageUtils.ts",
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
        index: 10089usize,
        id: "46092747970fb7f3",
        pattern: "^(\\w\\(\\w+\\):\\s*)?\\w+s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-stage/sources/stageUtils.ts",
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
        index: 10138usize,
        id: "8723775692ed1420",
        pattern: "^(f\\d+)?e\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/tab.ts",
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
        index: 9518usize,
        id: "b30f0e56d464f084",
        pattern: "^(@[^/]+\\/)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/init.js",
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
        index: 9519usize,
        id: "2e4c2107676a4d92",
        pattern: "^(@[^/]+\\/)?\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/arborist/build-ideal-tree.js",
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
        index: 10174usize,
        id: "5e5d03d0032ce2b7",
        pattern: "^(https?:)?\\/\\/[^/?#]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/HtmlEntryDependency.js",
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
        index: 9769usize,
        id: "2f4dd2da78667591",
        pattern: "^([^-+]+)?(?:-([^+]+))?(?:\\+(.+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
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
        index: 10249usize,
        id: "aba1b3d0c536e81a",
        pattern: "^(revert: )?(feat|fix|docs|dx|style|refactor|perf|test|workflow|build|ci|chore|types|wip|release)(\\(.+\\))?: .{1,50}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/scripts/verify-commit.js",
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
        index: 10110usize,
        id: "1e685efe9c227a07",
        pattern: "^(async-)?node((\\d+)(?:\\.(\\d+))?)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 9027usize,
        id: "77b8ce678d2b3718",
        pattern: "^(?:(?<cacheKey>(?<cacheVersion>[0-9]+)(?<cacheSpec>.*))\\/)?(?<hash>.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/Cache.ts",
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
        index: 9230usize,
        id: "6f1c4e5f1d35736b",
        pattern: "^(?:\\w+\\s*:\\s*)?\\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rule-tester/rule-tester.js",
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
        index: 9152usize,
        id: "98e408af08c11d31",
        pattern: "^(?:[_\\p{L}][_0-9\\p{L}]*)?\\(.*\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
        index: 9084usize,
        id: "027ad77ba487b416",
        pattern: "^(?:@([^/]+?)\\/)?([^@/]+?)(?:@(.+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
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
        index: 9083usize,
        id: "d20268272028456b",
        pattern: "^(?:@([^/]+?)\\/)?([^@/]+?)(?:@(.+))$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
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
        index: 9082usize,
        id: "369ba717245a793a",
        pattern: "^(?:@([^/]+?)\\/)?([^@/]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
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
        index: 9301usize,
        id: "24f9bed1f044bd1a",
        pattern: "^(?:partial\\s+)?interface(?:\\s+mixin)?\\s+(\\w+)[^{;]*\\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 9086usize,
        id: "ecc49bc778412bc1",
        pattern: "^(?:@[^\\\\/]+[\\\\/])?[^\\\\/]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/ConsumeSharedPlugin.js",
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
        index: 9085usize,
        id: "9557fe3670bec9ab",
        pattern: "^(?:@[^/]+\\/)?astro-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/create-vite.ts",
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
        index: 9051usize,
        id: "12b15fdc5698ae5e",
        pattern: "^(?:-\\w+-)?animation-name$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/style/pluginScoped.ts",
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
        index: 9050usize,
        id: "606589c0089f1a82",
        pattern: "^(?:-\\w+-)?animation$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/style/pluginScoped.ts",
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
        index: 9052usize,
        id: "8c99db046fef9688",
        pattern: "^(?:-\\w+-)?image-set$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
    fn setup_native_785d81916c820872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_785D81916C820872,
        GROUP_NAME,
        "count_javascript_s_s_d_nn_785d81916c820872"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_785d81916c820872)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_785d81916c820872)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_785d81916c820872)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_785d81916c820872)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_785d81916c820872)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_785d81916c820872)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_785d81916c820872)]
    #[bench::zero_run(args = (7usize), setup = setup_native_785d81916c820872)]
    #[bench::space_run(args = (8usize), setup = setup_native_785d81916c820872)]
    #[bench::newline_run(args = (9usize), setup = setup_native_785d81916c820872)]
    #[bench::alternating(args = (10usize), setup = setup_native_785d81916c820872)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_785d81916c820872)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_785d81916c820872)]
    fn native_785d81916c820872(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_785d81916c820872"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_785d81916c820872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_785D81916C820872,
        GROUP_NAME,
        "count_rust_s_s_d_nn_785d81916c820872"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_785d81916c820872)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_785d81916c820872)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_785d81916c820872)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_785d81916c820872)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_785d81916c820872)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_785d81916c820872)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_785d81916c820872)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_785d81916c820872)]
    #[bench::space_run(args = (8usize), setup = setup_rust_785d81916c820872)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_785d81916c820872)]
    #[bench::alternating(args = (10usize), setup = setup_rust_785d81916c820872)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_785d81916c820872)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_785d81916c820872)]
    fn rust_785d81916c820872(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_785d81916c820872"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_785d81916c820872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_785D81916C820872,
        GROUP_NAME,
        "count_rust_s_s_d_nn_785d81916c820872"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_785d81916c820872)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_785d81916c820872)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_785d81916c820872)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_785d81916c820872)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_785d81916c820872)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_785d81916c820872)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_785d81916c820872)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_785d81916c820872)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_785d81916c820872)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_785d81916c820872)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_785d81916c820872)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_785d81916c820872)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_785d81916c820872)]
    fn reference_785d81916c820872(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_785d81916c820872"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d300f67ad0bcdf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D300F67AD0BCDF1,
        GROUP_NAME,
        "count_javascript_s_async_s_w_5d300f67ad0bcdf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d300f67ad0bcdf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d300f67ad0bcdf1)]
    fn native_5d300f67ad0bcdf1(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d300f67ad0bcdf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d300f67ad0bcdf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D300F67AD0BCDF1,
        GROUP_NAME,
        "count_rust_s_async_s_w_5d300f67ad0bcdf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d300f67ad0bcdf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d300f67ad0bcdf1)]
    fn rust_5d300f67ad0bcdf1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d300f67ad0bcdf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d300f67ad0bcdf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D300F67AD0BCDF1,
        GROUP_NAME,
        "count_rust_s_async_s_w_5d300f67ad0bcdf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d300f67ad0bcdf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d300f67ad0bcdf1)]
    fn reference_5d300f67ad0bcdf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d300f67ad0bcdf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99a3c968aeb7712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99A3C968AEB7712E,
        GROUP_NAME,
        "count_javascript_a_za_z0_9_99a3c968aeb7712e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::space_run(args = (8usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::alternating(args = (10usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99a3c968aeb7712e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99a3c968aeb7712e)]
    fn native_99a3c968aeb7712e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99a3c968aeb7712e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99a3c968aeb7712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99A3C968AEB7712E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_99a3c968aeb7712e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99a3c968aeb7712e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99a3c968aeb7712e)]
    fn rust_99a3c968aeb7712e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99a3c968aeb7712e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99a3c968aeb7712e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99A3C968AEB7712E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_99a3c968aeb7712e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99a3c968aeb7712e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99a3c968aeb7712e)]
    fn reference_99a3c968aeb7712e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99a3c968aeb7712e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06cb63288b9101e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06CB63288B9101E9,
        GROUP_NAME,
        "count_javascript_s_s_s_06cb63288b9101e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06cb63288b9101e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06cb63288b9101e9)]
    fn native_06cb63288b9101e9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06cb63288b9101e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06cb63288b9101e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06CB63288B9101E9, GROUP_NAME, "count_rust_s_s_s_06cb63288b9101e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06cb63288b9101e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06cb63288b9101e9)]
    fn rust_06cb63288b9101e9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06cb63288b9101e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06cb63288b9101e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06CB63288B9101E9,
        GROUP_NAME,
        "count_rust_s_s_s_06cb63288b9101e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06cb63288b9101e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06cb63288b9101e9)]
    fn reference_06cb63288b9101e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06cb63288b9101e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cc39ab3169baef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CC39AB3169BAEF4,
        GROUP_NAME,
        "count_rust_pattern_2cc39ab3169baef4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cc39ab3169baef4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cc39ab3169baef4)]
    fn rust_2cc39ab3169baef4(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cc39ab3169baef4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cc39ab3169baef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CC39AB3169BAEF4,
        GROUP_NAME,
        "count_rust_pattern_2cc39ab3169baef4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cc39ab3169baef4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cc39ab3169baef4)]
    fn reference_2cc39ab3169baef4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cc39ab3169baef4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29cd4c0beeb7e0ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29CD4C0BEEB7E0EA,
        GROUP_NAME,
        "count_javascript_html_svg_w_element_29cd4c0beeb7e0ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29cd4c0beeb7e0ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29cd4c0beeb7e0ea)]
    fn native_29cd4c0beeb7e0ea(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29cd4c0beeb7e0ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29cd4c0beeb7e0ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29CD4C0BEEB7E0EA,
        GROUP_NAME,
        "count_rust_html_svg_w_element_29cd4c0beeb7e0ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29cd4c0beeb7e0ea)]
    fn rust_29cd4c0beeb7e0ea(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29cd4c0beeb7e0ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29cd4c0beeb7e0ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29CD4C0BEEB7E0EA,
        GROUP_NAME,
        "count_rust_html_svg_w_element_29cd4c0beeb7e0ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29cd4c0beeb7e0ea)]
    fn reference_29cd4c0beeb7e0ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29cd4c0beeb7e0ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ffc50b33a5b2cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FFC50B33A5B2CB3,
        GROUP_NAME,
        "count_javascript_a_z_a_z_5ffc50b33a5b2cb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ffc50b33a5b2cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ffc50b33a5b2cb3)]
    fn native_5ffc50b33a5b2cb3(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ffc50b33a5b2cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ffc50b33a5b2cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FFC50B33A5B2CB3,
        GROUP_NAME,
        "count_rust_a_z_a_z_5ffc50b33a5b2cb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ffc50b33a5b2cb3)]
    fn rust_5ffc50b33a5b2cb3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ffc50b33a5b2cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ffc50b33a5b2cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FFC50B33A5B2CB3,
        GROUP_NAME,
        "count_rust_a_z_a_z_5ffc50b33a5b2cb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ffc50b33a5b2cb3)]
    fn reference_5ffc50b33a5b2cb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ffc50b33a5b2cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_610e8b1b3098bbbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_610E8B1B3098BBBB,
        GROUP_NAME,
        "count_rust_a_f0_9_610e8b1b3098bbbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_610e8b1b3098bbbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_610e8b1b3098bbbb)]
    fn rust_610e8b1b3098bbbb(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_610e8b1b3098bbbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_610e8b1b3098bbbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_610E8B1B3098BBBB,
        GROUP_NAME,
        "count_rust_a_f0_9_610e8b1b3098bbbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_610e8b1b3098bbbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_610e8b1b3098bbbb)]
    fn reference_610e8b1b3098bbbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_610e8b1b3098bbbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd5856a7e15b4905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD5856A7E15B4905,
        GROUP_NAME,
        "count_rust_base64_s_s_cd5856a7e15b4905"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd5856a7e15b4905)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd5856a7e15b4905)]
    fn rust_cd5856a7e15b4905(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd5856a7e15b4905"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd5856a7e15b4905(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD5856A7E15B4905,
        GROUP_NAME,
        "count_rust_base64_s_s_cd5856a7e15b4905"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd5856a7e15b4905)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd5856a7e15b4905)]
    fn reference_cd5856a7e15b4905(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd5856a7e15b4905"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e524f169a08ddaa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E524F169A08DDAA4,
        GROUP_NAME,
        "count_javascript_pattern_e524f169a08ddaa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e524f169a08ddaa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e524f169a08ddaa4)]
    fn native_e524f169a08ddaa4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e524f169a08ddaa4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e524f169a08ddaa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E524F169A08DDAA4,
        GROUP_NAME,
        "count_rust_pattern_e524f169a08ddaa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e524f169a08ddaa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e524f169a08ddaa4)]
    fn rust_e524f169a08ddaa4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e524f169a08ddaa4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e524f169a08ddaa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E524F169A08DDAA4,
        GROUP_NAME,
        "count_rust_pattern_e524f169a08ddaa4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e524f169a08ddaa4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e524f169a08ddaa4)]
    fn reference_e524f169a08ddaa4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e524f169a08ddaa4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bc683abd7916f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BC683ABD7916F84,
        GROUP_NAME,
        "count_javascript_a_z_4bc683abd7916f84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bc683abd7916f84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bc683abd7916f84)]
    fn native_4bc683abd7916f84(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bc683abd7916f84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bc683abd7916f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4BC683ABD7916F84, GROUP_NAME, "count_rust_a_z_4bc683abd7916f84")]
    #[bench::empty(args = (0usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bc683abd7916f84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bc683abd7916f84)]
    fn rust_4bc683abd7916f84(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bc683abd7916f84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bc683abd7916f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BC683ABD7916F84,
        GROUP_NAME,
        "count_rust_a_z_4bc683abd7916f84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bc683abd7916f84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bc683abd7916f84)]
    fn reference_4bc683abd7916f84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bc683abd7916f84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d29051120a0eb79a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D29051120A0EB79A,
        GROUP_NAME,
        "count_javascript_w_w_s_a_d29051120a0eb79a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d29051120a0eb79a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d29051120a0eb79a)]
    fn native_d29051120a0eb79a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d29051120a0eb79a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d29051120a0eb79a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D29051120A0EB79A,
        GROUP_NAME,
        "count_rust_w_w_s_a_d29051120a0eb79a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d29051120a0eb79a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d29051120a0eb79a)]
    fn rust_d29051120a0eb79a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d29051120a0eb79a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d29051120a0eb79a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D29051120A0EB79A,
        GROUP_NAME,
        "count_rust_w_w_s_a_d29051120a0eb79a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d29051120a0eb79a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d29051120a0eb79a)]
    fn reference_d29051120a0eb79a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d29051120a0eb79a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46092747970fb7f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46092747970FB7F3,
        GROUP_NAME,
        "count_javascript_w_w_s_w_46092747970fb7f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46092747970fb7f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46092747970fb7f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46092747970fb7f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46092747970fb7f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46092747970fb7f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46092747970fb7f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46092747970fb7f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46092747970fb7f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_46092747970fb7f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46092747970fb7f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_46092747970fb7f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46092747970fb7f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46092747970fb7f3)]
    fn native_46092747970fb7f3(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46092747970fb7f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46092747970fb7f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46092747970FB7F3,
        GROUP_NAME,
        "count_rust_w_w_s_w_46092747970fb7f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46092747970fb7f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46092747970fb7f3)]
    fn rust_46092747970fb7f3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46092747970fb7f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46092747970fb7f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46092747970FB7F3,
        GROUP_NAME,
        "count_rust_w_w_s_w_46092747970fb7f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46092747970fb7f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46092747970fb7f3)]
    fn reference_46092747970fb7f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46092747970fb7f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8723775692ed1420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8723775692ED1420,
        GROUP_NAME,
        "count_javascript_f_d_e_d_8723775692ed1420"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8723775692ed1420)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8723775692ed1420)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8723775692ed1420)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8723775692ed1420)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8723775692ed1420)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8723775692ed1420)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8723775692ed1420)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8723775692ed1420)]
    #[bench::space_run(args = (8usize), setup = setup_native_8723775692ed1420)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8723775692ed1420)]
    #[bench::alternating(args = (10usize), setup = setup_native_8723775692ed1420)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8723775692ed1420)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8723775692ed1420)]
    fn native_8723775692ed1420(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8723775692ed1420"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8723775692ed1420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8723775692ED1420,
        GROUP_NAME,
        "count_rust_f_d_e_d_8723775692ed1420"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8723775692ed1420)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8723775692ed1420)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8723775692ed1420)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8723775692ed1420)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8723775692ed1420)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8723775692ed1420)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8723775692ed1420)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8723775692ed1420)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8723775692ed1420)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8723775692ed1420)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8723775692ed1420)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8723775692ed1420)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8723775692ed1420)]
    fn rust_8723775692ed1420(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8723775692ed1420"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8723775692ed1420(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8723775692ED1420,
        GROUP_NAME,
        "count_rust_f_d_e_d_8723775692ed1420"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8723775692ed1420)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8723775692ed1420)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8723775692ed1420)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8723775692ed1420)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8723775692ed1420)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8723775692ed1420)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8723775692ed1420)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8723775692ed1420)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8723775692ed1420)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8723775692ed1420)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8723775692ed1420)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8723775692ed1420)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8723775692ed1420)]
    fn reference_8723775692ed1420(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8723775692ed1420"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b30f0e56d464f084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B30F0E56D464F084,
        GROUP_NAME,
        "count_rust_pattern_b30f0e56d464f084"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b30f0e56d464f084)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b30f0e56d464f084)]
    fn rust_b30f0e56d464f084(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b30f0e56d464f084"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b30f0e56d464f084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B30F0E56D464F084,
        GROUP_NAME,
        "count_rust_pattern_b30f0e56d464f084"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b30f0e56d464f084)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b30f0e56d464f084)]
    fn reference_b30f0e56d464f084(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b30f0e56d464f084"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e4c2107676a4d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E4C2107676A4D92,
        GROUP_NAME,
        "count_rust_pattern_2e4c2107676a4d92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e4c2107676a4d92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e4c2107676a4d92)]
    fn rust_2e4c2107676a4d92(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e4c2107676a4d92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e4c2107676a4d92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E4C2107676A4D92,
        GROUP_NAME,
        "count_rust_pattern_2e4c2107676a4d92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e4c2107676a4d92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e4c2107676a4d92)]
    fn reference_2e4c2107676a4d92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e4c2107676a4d92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e5d03d0032ce2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E5D03D0032CE2B7, GROUP_NAME, "count_rust_https_5e5d03d0032ce2b7")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e5d03d0032ce2b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e5d03d0032ce2b7)]
    fn rust_5e5d03d0032ce2b7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e5d03d0032ce2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e5d03d0032ce2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E5D03D0032CE2B7,
        GROUP_NAME,
        "count_rust_https_5e5d03d0032ce2b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e5d03d0032ce2b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e5d03d0032ce2b7)]
    fn reference_5e5d03d0032ce2b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e5d03d0032ce2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f4dd2da78667591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F4DD2DA78667591,
        GROUP_NAME,
        "count_javascript_pattern_2f4dd2da78667591"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f4dd2da78667591)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f4dd2da78667591)]
    fn native_2f4dd2da78667591(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f4dd2da78667591"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f4dd2da78667591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F4DD2DA78667591,
        GROUP_NAME,
        "count_rust_pattern_2f4dd2da78667591"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f4dd2da78667591)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f4dd2da78667591)]
    fn rust_2f4dd2da78667591(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f4dd2da78667591"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f4dd2da78667591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F4DD2DA78667591,
        GROUP_NAME,
        "count_rust_pattern_2f4dd2da78667591"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f4dd2da78667591)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f4dd2da78667591)]
    fn reference_2f4dd2da78667591(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f4dd2da78667591"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aba1b3d0c536e81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABA1B3D0C536E81A,
        GROUP_NAME,
        "count_javascript_revert_feat_fix_docs_aba1b3d0c536e81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::space_run(args = (8usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::alternating(args = (10usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aba1b3d0c536e81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aba1b3d0c536e81a)]
    fn native_aba1b3d0c536e81a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aba1b3d0c536e81a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aba1b3d0c536e81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABA1B3D0C536E81A,
        GROUP_NAME,
        "count_rust_revert_feat_fix_docs_aba1b3d0c536e81a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aba1b3d0c536e81a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aba1b3d0c536e81a)]
    fn rust_aba1b3d0c536e81a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aba1b3d0c536e81a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aba1b3d0c536e81a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABA1B3D0C536E81A,
        GROUP_NAME,
        "count_rust_revert_feat_fix_docs_aba1b3d0c536e81a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aba1b3d0c536e81a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aba1b3d0c536e81a)]
    fn reference_aba1b3d0c536e81a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aba1b3d0c536e81a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e685efe9c227a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E685EFE9C227A07,
        GROUP_NAME,
        "count_javascript_async_node_d_d_1e685efe9c227a07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e685efe9c227a07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e685efe9c227a07)]
    fn native_1e685efe9c227a07(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e685efe9c227a07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e685efe9c227a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E685EFE9C227A07,
        GROUP_NAME,
        "count_rust_async_node_d_d_1e685efe9c227a07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e685efe9c227a07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e685efe9c227a07)]
    fn rust_1e685efe9c227a07(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e685efe9c227a07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e685efe9c227a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E685EFE9C227A07,
        GROUP_NAME,
        "count_rust_async_node_d_d_1e685efe9c227a07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e685efe9c227a07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e685efe9c227a07)]
    fn reference_1e685efe9c227a07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e685efe9c227a07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77b8ce678d2b3718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77B8CE678D2B3718,
        GROUP_NAME,
        "count_javascript_cachekey_cacheversion_0_9_77b8ce678d2b3718"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::space_run(args = (8usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::alternating(args = (10usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77b8ce678d2b3718)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77b8ce678d2b3718)]
    fn native_77b8ce678d2b3718(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77b8ce678d2b3718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77b8ce678d2b3718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77B8CE678D2B3718,
        GROUP_NAME,
        "count_rust_cachekey_cacheversion_0_9_77b8ce678d2b3718"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77b8ce678d2b3718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77b8ce678d2b3718)]
    fn rust_77b8ce678d2b3718(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77b8ce678d2b3718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77b8ce678d2b3718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77B8CE678D2B3718,
        GROUP_NAME,
        "count_rust_cachekey_cacheversion_0_9_77b8ce678d2b3718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77b8ce678d2b3718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77b8ce678d2b3718)]
    fn reference_77b8ce678d2b3718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77b8ce678d2b3718"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f1c4e5f1d35736b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F1C4E5F1D35736B,
        GROUP_NAME,
        "count_javascript_w_s_s_6f1c4e5f1d35736b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f1c4e5f1d35736b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f1c4e5f1d35736b)]
    fn native_6f1c4e5f1d35736b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f1c4e5f1d35736b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f1c4e5f1d35736b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F1C4E5F1D35736B, GROUP_NAME, "count_rust_w_s_s_6f1c4e5f1d35736b")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f1c4e5f1d35736b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f1c4e5f1d35736b)]
    fn rust_6f1c4e5f1d35736b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f1c4e5f1d35736b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f1c4e5f1d35736b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F1C4E5F1D35736B,
        GROUP_NAME,
        "count_rust_w_s_s_6f1c4e5f1d35736b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f1c4e5f1d35736b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f1c4e5f1d35736b)]
    fn reference_6f1c4e5f1d35736b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f1c4e5f1d35736b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98e408af08c11d31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98E408AF08C11D31,
        GROUP_NAME,
        "count_javascript_p_l_0_9_98e408af08c11d31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98e408af08c11d31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98e408af08c11d31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98e408af08c11d31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98e408af08c11d31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98e408af08c11d31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98e408af08c11d31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98e408af08c11d31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98e408af08c11d31)]
    #[bench::space_run(args = (8usize), setup = setup_native_98e408af08c11d31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98e408af08c11d31)]
    #[bench::alternating(args = (10usize), setup = setup_native_98e408af08c11d31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98e408af08c11d31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98e408af08c11d31)]
    fn native_98e408af08c11d31(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98e408af08c11d31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98e408af08c11d31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98E408AF08C11D31,
        GROUP_NAME,
        "count_rust_p_l_0_9_98e408af08c11d31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98e408af08c11d31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98e408af08c11d31)]
    fn rust_98e408af08c11d31(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98e408af08c11d31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98e408af08c11d31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98E408AF08C11D31,
        GROUP_NAME,
        "count_rust_p_l_0_9_98e408af08c11d31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98e408af08c11d31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98e408af08c11d31)]
    fn reference_98e408af08c11d31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98e408af08c11d31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_027ad77ba487b416(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_027AD77BA487B416,
        GROUP_NAME,
        "count_javascript_pattern_027ad77ba487b416"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_027ad77ba487b416)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_027ad77ba487b416)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_027ad77ba487b416)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_027ad77ba487b416)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_027ad77ba487b416)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_027ad77ba487b416)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_027ad77ba487b416)]
    #[bench::zero_run(args = (7usize), setup = setup_native_027ad77ba487b416)]
    #[bench::space_run(args = (8usize), setup = setup_native_027ad77ba487b416)]
    #[bench::newline_run(args = (9usize), setup = setup_native_027ad77ba487b416)]
    #[bench::alternating(args = (10usize), setup = setup_native_027ad77ba487b416)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_027ad77ba487b416)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_027ad77ba487b416)]
    fn native_027ad77ba487b416(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_027ad77ba487b416"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_027ad77ba487b416(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_027AD77BA487B416,
        GROUP_NAME,
        "count_rust_pattern_027ad77ba487b416"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::space_run(args = (8usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::alternating(args = (10usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_027ad77ba487b416)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_027ad77ba487b416)]
    fn rust_027ad77ba487b416(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_027ad77ba487b416"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_027ad77ba487b416(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_027AD77BA487B416,
        GROUP_NAME,
        "count_rust_pattern_027ad77ba487b416"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_027ad77ba487b416)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_027ad77ba487b416)]
    fn reference_027ad77ba487b416(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_027ad77ba487b416"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d20268272028456b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D20268272028456B,
        GROUP_NAME,
        "count_javascript_pattern_d20268272028456b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d20268272028456b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d20268272028456b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d20268272028456b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d20268272028456b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d20268272028456b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d20268272028456b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d20268272028456b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d20268272028456b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d20268272028456b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d20268272028456b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d20268272028456b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d20268272028456b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d20268272028456b)]
    fn native_d20268272028456b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d20268272028456b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d20268272028456b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D20268272028456B,
        GROUP_NAME,
        "count_rust_pattern_d20268272028456b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d20268272028456b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d20268272028456b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d20268272028456b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d20268272028456b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d20268272028456b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d20268272028456b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d20268272028456b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d20268272028456b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d20268272028456b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d20268272028456b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d20268272028456b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d20268272028456b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d20268272028456b)]
    fn rust_d20268272028456b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d20268272028456b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d20268272028456b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D20268272028456B,
        GROUP_NAME,
        "count_rust_pattern_d20268272028456b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d20268272028456b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d20268272028456b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d20268272028456b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d20268272028456b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d20268272028456b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d20268272028456b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d20268272028456b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d20268272028456b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d20268272028456b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d20268272028456b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d20268272028456b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d20268272028456b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d20268272028456b)]
    fn reference_d20268272028456b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d20268272028456b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_369ba717245a793a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_369BA717245A793A,
        GROUP_NAME,
        "count_rust_pattern_369ba717245a793a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_369ba717245a793a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_369ba717245a793a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_369ba717245a793a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_369ba717245a793a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_369ba717245a793a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_369ba717245a793a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_369ba717245a793a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_369ba717245a793a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_369ba717245a793a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_369ba717245a793a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_369ba717245a793a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_369ba717245a793a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_369ba717245a793a)]
    fn rust_369ba717245a793a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_369ba717245a793a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_369ba717245a793a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_369BA717245A793A,
        GROUP_NAME,
        "count_rust_pattern_369ba717245a793a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_369ba717245a793a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_369ba717245a793a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_369ba717245a793a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_369ba717245a793a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_369ba717245a793a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_369ba717245a793a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_369ba717245a793a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_369ba717245a793a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_369ba717245a793a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_369ba717245a793a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_369ba717245a793a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_369ba717245a793a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_369ba717245a793a)]
    fn reference_369ba717245a793a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_369ba717245a793a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24f9bed1f044bd1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24F9BED1F044BD1A,
        GROUP_NAME,
        "count_javascript_partial_s_interface_s_24f9bed1f044bd1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24f9bed1f044bd1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24f9bed1f044bd1a)]
    fn native_24f9bed1f044bd1a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24f9bed1f044bd1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24f9bed1f044bd1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24F9BED1F044BD1A,
        GROUP_NAME,
        "count_rust_partial_s_interface_s_24f9bed1f044bd1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24f9bed1f044bd1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24f9bed1f044bd1a)]
    fn rust_24f9bed1f044bd1a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24f9bed1f044bd1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24f9bed1f044bd1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24F9BED1F044BD1A,
        GROUP_NAME,
        "count_rust_partial_s_interface_s_24f9bed1f044bd1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24f9bed1f044bd1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24f9bed1f044bd1a)]
    fn reference_24f9bed1f044bd1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24f9bed1f044bd1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc49bc778412bc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECC49BC778412BC1,
        GROUP_NAME,
        "count_rust_pattern_ecc49bc778412bc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc49bc778412bc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc49bc778412bc1)]
    fn rust_ecc49bc778412bc1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc49bc778412bc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc49bc778412bc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC49BC778412BC1,
        GROUP_NAME,
        "count_rust_pattern_ecc49bc778412bc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc49bc778412bc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc49bc778412bc1)]
    fn reference_ecc49bc778412bc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc49bc778412bc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9557fe3670bec9ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9557FE3670BEC9AB, GROUP_NAME, "count_rust_astro_9557fe3670bec9ab")]
    #[bench::empty(args = (0usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9557fe3670bec9ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9557fe3670bec9ab)]
    fn rust_9557fe3670bec9ab(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9557fe3670bec9ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9557fe3670bec9ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9557FE3670BEC9AB,
        GROUP_NAME,
        "count_rust_astro_9557fe3670bec9ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9557fe3670bec9ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9557fe3670bec9ab)]
    fn reference_9557fe3670bec9ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9557fe3670bec9ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12b15fdc5698ae5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12B15FDC5698AE5E,
        GROUP_NAME,
        "count_javascript_w_animation_name_12b15fdc5698ae5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12b15fdc5698ae5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12b15fdc5698ae5e)]
    fn native_12b15fdc5698ae5e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12b15fdc5698ae5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12b15fdc5698ae5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12B15FDC5698AE5E,
        GROUP_NAME,
        "count_rust_w_animation_name_12b15fdc5698ae5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12b15fdc5698ae5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12b15fdc5698ae5e)]
    fn rust_12b15fdc5698ae5e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12b15fdc5698ae5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12b15fdc5698ae5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12B15FDC5698AE5E,
        GROUP_NAME,
        "count_rust_w_animation_name_12b15fdc5698ae5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12b15fdc5698ae5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12b15fdc5698ae5e)]
    fn reference_12b15fdc5698ae5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12b15fdc5698ae5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_606589c0089f1a82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_606589C0089F1A82,
        GROUP_NAME,
        "count_javascript_w_animation_606589c0089f1a82"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_606589c0089f1a82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_606589c0089f1a82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_606589c0089f1a82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_606589c0089f1a82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_606589c0089f1a82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_606589c0089f1a82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_606589c0089f1a82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_606589c0089f1a82)]
    #[bench::space_run(args = (8usize), setup = setup_native_606589c0089f1a82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_606589c0089f1a82)]
    #[bench::alternating(args = (10usize), setup = setup_native_606589c0089f1a82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_606589c0089f1a82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_606589c0089f1a82)]
    fn native_606589c0089f1a82(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_606589c0089f1a82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_606589c0089f1a82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_606589C0089F1A82,
        GROUP_NAME,
        "count_rust_w_animation_606589c0089f1a82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_606589c0089f1a82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_606589c0089f1a82)]
    fn rust_606589c0089f1a82(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_606589c0089f1a82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_606589c0089f1a82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_606589C0089F1A82,
        GROUP_NAME,
        "count_rust_w_animation_606589c0089f1a82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_606589c0089f1a82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_606589c0089f1a82)]
    fn reference_606589c0089f1a82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_606589c0089f1a82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c99db046fef9688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C99DB046FEF9688,
        GROUP_NAME,
        "count_javascript_w_image_set_8c99db046fef9688"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c99db046fef9688)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c99db046fef9688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c99db046fef9688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c99db046fef9688)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c99db046fef9688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c99db046fef9688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c99db046fef9688)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c99db046fef9688)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c99db046fef9688)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c99db046fef9688)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c99db046fef9688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c99db046fef9688)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c99db046fef9688)]
    fn native_8c99db046fef9688(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c99db046fef9688"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c99db046fef9688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C99DB046FEF9688,
        GROUP_NAME,
        "count_rust_w_image_set_8c99db046fef9688"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c99db046fef9688)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c99db046fef9688)]
    fn rust_8c99db046fef9688(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c99db046fef9688"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c99db046fef9688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C99DB046FEF9688,
        GROUP_NAME,
        "count_rust_w_image_set_8c99db046fef9688"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c99db046fef9688)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c99db046fef9688)]
    fn reference_8c99db046fef9688(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c99db046fef9688"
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
                criterion::BenchmarkId::new(NATIVE_785D81916C820872.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_785d81916c820872(regime);
                    bencher.iter(|| native_785d81916c820872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_785D81916C820872.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_785d81916c820872(regime);
                    bencher.iter(|| rust_785d81916c820872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_785D81916C820872.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_785d81916c820872(regime);
                    bencher.iter(|| reference_785d81916c820872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D300F67AD0BCDF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d300f67ad0bcdf1(regime);
                    bencher.iter(|| native_5d300f67ad0bcdf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D300F67AD0BCDF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d300f67ad0bcdf1(regime);
                    bencher.iter(|| rust_5d300f67ad0bcdf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D300F67AD0BCDF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d300f67ad0bcdf1(regime);
                    bencher.iter(|| reference_5d300f67ad0bcdf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99A3C968AEB7712E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99a3c968aeb7712e(regime);
                    bencher.iter(|| native_99a3c968aeb7712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99A3C968AEB7712E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99a3c968aeb7712e(regime);
                    bencher.iter(|| rust_99a3c968aeb7712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99A3C968AEB7712E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99a3c968aeb7712e(regime);
                    bencher.iter(|| reference_99a3c968aeb7712e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06CB63288B9101E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06cb63288b9101e9(regime);
                    bencher.iter(|| native_06cb63288b9101e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06CB63288B9101E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06cb63288b9101e9(regime);
                    bencher.iter(|| rust_06cb63288b9101e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06CB63288B9101E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06cb63288b9101e9(regime);
                    bencher.iter(|| reference_06cb63288b9101e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CC39AB3169BAEF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cc39ab3169baef4(regime);
                    bencher.iter(|| rust_2cc39ab3169baef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CC39AB3169BAEF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cc39ab3169baef4(regime);
                    bencher.iter(|| reference_2cc39ab3169baef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29CD4C0BEEB7E0EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29cd4c0beeb7e0ea(regime);
                    bencher.iter(|| native_29cd4c0beeb7e0ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29CD4C0BEEB7E0EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29cd4c0beeb7e0ea(regime);
                    bencher.iter(|| rust_29cd4c0beeb7e0ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29CD4C0BEEB7E0EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29cd4c0beeb7e0ea(regime);
                    bencher.iter(|| reference_29cd4c0beeb7e0ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FFC50B33A5B2CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ffc50b33a5b2cb3(regime);
                    bencher.iter(|| native_5ffc50b33a5b2cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FFC50B33A5B2CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ffc50b33a5b2cb3(regime);
                    bencher.iter(|| rust_5ffc50b33a5b2cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FFC50B33A5B2CB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ffc50b33a5b2cb3(regime);
                    bencher.iter(|| reference_5ffc50b33a5b2cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_610E8B1B3098BBBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_610e8b1b3098bbbb(regime);
                    bencher.iter(|| rust_610e8b1b3098bbbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_610E8B1B3098BBBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_610e8b1b3098bbbb(regime);
                    bencher.iter(|| reference_610e8b1b3098bbbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD5856A7E15B4905.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd5856a7e15b4905(regime);
                    bencher.iter(|| rust_cd5856a7e15b4905(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD5856A7E15B4905.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd5856a7e15b4905(regime);
                    bencher.iter(|| reference_cd5856a7e15b4905(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E524F169A08DDAA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e524f169a08ddaa4(regime);
                    bencher.iter(|| native_e524f169a08ddaa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E524F169A08DDAA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e524f169a08ddaa4(regime);
                    bencher.iter(|| rust_e524f169a08ddaa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E524F169A08DDAA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e524f169a08ddaa4(regime);
                    bencher.iter(|| reference_e524f169a08ddaa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BC683ABD7916F84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bc683abd7916f84(regime);
                    bencher.iter(|| native_4bc683abd7916f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BC683ABD7916F84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bc683abd7916f84(regime);
                    bencher.iter(|| rust_4bc683abd7916f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BC683ABD7916F84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bc683abd7916f84(regime);
                    bencher.iter(|| reference_4bc683abd7916f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D29051120A0EB79A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d29051120a0eb79a(regime);
                    bencher.iter(|| native_d29051120a0eb79a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D29051120A0EB79A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d29051120a0eb79a(regime);
                    bencher.iter(|| rust_d29051120a0eb79a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D29051120A0EB79A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d29051120a0eb79a(regime);
                    bencher.iter(|| reference_d29051120a0eb79a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46092747970FB7F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46092747970fb7f3(regime);
                    bencher.iter(|| native_46092747970fb7f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46092747970FB7F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46092747970fb7f3(regime);
                    bencher.iter(|| rust_46092747970fb7f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46092747970FB7F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46092747970fb7f3(regime);
                    bencher.iter(|| reference_46092747970fb7f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8723775692ED1420.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8723775692ed1420(regime);
                    bencher.iter(|| native_8723775692ed1420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8723775692ED1420.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8723775692ed1420(regime);
                    bencher.iter(|| rust_8723775692ed1420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8723775692ED1420.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8723775692ed1420(regime);
                    bencher.iter(|| reference_8723775692ed1420(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B30F0E56D464F084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b30f0e56d464f084(regime);
                    bencher.iter(|| rust_b30f0e56d464f084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B30F0E56D464F084.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b30f0e56d464f084(regime);
                    bencher.iter(|| reference_b30f0e56d464f084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E4C2107676A4D92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e4c2107676a4d92(regime);
                    bencher.iter(|| rust_2e4c2107676a4d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E4C2107676A4D92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e4c2107676a4d92(regime);
                    bencher.iter(|| reference_2e4c2107676a4d92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E5D03D0032CE2B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e5d03d0032ce2b7(regime);
                    bencher.iter(|| rust_5e5d03d0032ce2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E5D03D0032CE2B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e5d03d0032ce2b7(regime);
                    bencher.iter(|| reference_5e5d03d0032ce2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F4DD2DA78667591.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f4dd2da78667591(regime);
                    bencher.iter(|| native_2f4dd2da78667591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F4DD2DA78667591.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f4dd2da78667591(regime);
                    bencher.iter(|| rust_2f4dd2da78667591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F4DD2DA78667591.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f4dd2da78667591(regime);
                    bencher.iter(|| reference_2f4dd2da78667591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABA1B3D0C536E81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aba1b3d0c536e81a(regime);
                    bencher.iter(|| native_aba1b3d0c536e81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABA1B3D0C536E81A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aba1b3d0c536e81a(regime);
                    bencher.iter(|| rust_aba1b3d0c536e81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABA1B3D0C536E81A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aba1b3d0c536e81a(regime);
                    bencher.iter(|| reference_aba1b3d0c536e81a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E685EFE9C227A07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e685efe9c227a07(regime);
                    bencher.iter(|| native_1e685efe9c227a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E685EFE9C227A07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e685efe9c227a07(regime);
                    bencher.iter(|| rust_1e685efe9c227a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E685EFE9C227A07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e685efe9c227a07(regime);
                    bencher.iter(|| reference_1e685efe9c227a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77B8CE678D2B3718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77b8ce678d2b3718(regime);
                    bencher.iter(|| native_77b8ce678d2b3718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77B8CE678D2B3718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77b8ce678d2b3718(regime);
                    bencher.iter(|| rust_77b8ce678d2b3718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77B8CE678D2B3718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77b8ce678d2b3718(regime);
                    bencher.iter(|| reference_77b8ce678d2b3718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F1C4E5F1D35736B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f1c4e5f1d35736b(regime);
                    bencher.iter(|| native_6f1c4e5f1d35736b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F1C4E5F1D35736B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f1c4e5f1d35736b(regime);
                    bencher.iter(|| rust_6f1c4e5f1d35736b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F1C4E5F1D35736B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f1c4e5f1d35736b(regime);
                    bencher.iter(|| reference_6f1c4e5f1d35736b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98E408AF08C11D31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98e408af08c11d31(regime);
                    bencher.iter(|| native_98e408af08c11d31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98E408AF08C11D31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98e408af08c11d31(regime);
                    bencher.iter(|| rust_98e408af08c11d31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98E408AF08C11D31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98e408af08c11d31(regime);
                    bencher.iter(|| reference_98e408af08c11d31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_027AD77BA487B416.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_027ad77ba487b416(regime);
                    bencher.iter(|| native_027ad77ba487b416(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_027AD77BA487B416.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_027ad77ba487b416(regime);
                    bencher.iter(|| rust_027ad77ba487b416(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_027AD77BA487B416.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_027ad77ba487b416(regime);
                    bencher.iter(|| reference_027ad77ba487b416(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D20268272028456B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d20268272028456b(regime);
                    bencher.iter(|| native_d20268272028456b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D20268272028456B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d20268272028456b(regime);
                    bencher.iter(|| rust_d20268272028456b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D20268272028456B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d20268272028456b(regime);
                    bencher.iter(|| reference_d20268272028456b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_369BA717245A793A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_369ba717245a793a(regime);
                    bencher.iter(|| rust_369ba717245a793a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_369BA717245A793A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_369ba717245a793a(regime);
                    bencher.iter(|| reference_369ba717245a793a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24F9BED1F044BD1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24f9bed1f044bd1a(regime);
                    bencher.iter(|| native_24f9bed1f044bd1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24F9BED1F044BD1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24f9bed1f044bd1a(regime);
                    bencher.iter(|| rust_24f9bed1f044bd1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24F9BED1F044BD1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24f9bed1f044bd1a(regime);
                    bencher.iter(|| reference_24f9bed1f044bd1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC49BC778412BC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc49bc778412bc1(regime);
                    bencher.iter(|| rust_ecc49bc778412bc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC49BC778412BC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc49bc778412bc1(regime);
                    bencher.iter(|| reference_ecc49bc778412bc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9557FE3670BEC9AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9557fe3670bec9ab(regime);
                    bencher.iter(|| rust_9557fe3670bec9ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9557FE3670BEC9AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9557fe3670bec9ab(regime);
                    bencher.iter(|| reference_9557fe3670bec9ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12B15FDC5698AE5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12b15fdc5698ae5e(regime);
                    bencher.iter(|| native_12b15fdc5698ae5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12B15FDC5698AE5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12b15fdc5698ae5e(regime);
                    bencher.iter(|| rust_12b15fdc5698ae5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12B15FDC5698AE5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12b15fdc5698ae5e(regime);
                    bencher.iter(|| reference_12b15fdc5698ae5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_606589C0089F1A82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_606589c0089f1a82(regime);
                    bencher.iter(|| native_606589c0089f1a82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_606589C0089F1A82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_606589c0089f1a82(regime);
                    bencher.iter(|| rust_606589c0089f1a82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_606589C0089F1A82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_606589c0089f1a82(regime);
                    bencher.iter(|| reference_606589c0089f1a82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C99DB046FEF9688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c99db046fef9688(regime);
                    bencher.iter(|| native_8c99db046fef9688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C99DB046FEF9688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c99db046fef9688(regime);
                    bencher.iter(|| rust_8c99db046fef9688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C99DB046FEF9688.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c99db046fef9688(regime);
                    bencher.iter(|| reference_8c99db046fef9688(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_785D81916C820872 , RUST_785D81916C820872 , REFERENCE_785D81916C820872 , NATIVE_5D300F67AD0BCDF1 , RUST_5D300F67AD0BCDF1 , REFERENCE_5D300F67AD0BCDF1 , NATIVE_99A3C968AEB7712E , RUST_99A3C968AEB7712E , REFERENCE_99A3C968AEB7712E , NATIVE_06CB63288B9101E9 , RUST_06CB63288B9101E9 , REFERENCE_06CB63288B9101E9 , RUST_2CC39AB3169BAEF4 , REFERENCE_2CC39AB3169BAEF4 , NATIVE_29CD4C0BEEB7E0EA , RUST_29CD4C0BEEB7E0EA , REFERENCE_29CD4C0BEEB7E0EA , NATIVE_5FFC50B33A5B2CB3 , RUST_5FFC50B33A5B2CB3 , REFERENCE_5FFC50B33A5B2CB3 , RUST_610E8B1B3098BBBB , REFERENCE_610E8B1B3098BBBB , RUST_CD5856A7E15B4905 , REFERENCE_CD5856A7E15B4905 , NATIVE_E524F169A08DDAA4 , RUST_E524F169A08DDAA4 , REFERENCE_E524F169A08DDAA4 , NATIVE_4BC683ABD7916F84 , RUST_4BC683ABD7916F84 , REFERENCE_4BC683ABD7916F84 , NATIVE_D29051120A0EB79A , RUST_D29051120A0EB79A , REFERENCE_D29051120A0EB79A , NATIVE_46092747970FB7F3 , RUST_46092747970FB7F3 , REFERENCE_46092747970FB7F3 , NATIVE_8723775692ED1420 , RUST_8723775692ED1420 , REFERENCE_8723775692ED1420 , RUST_B30F0E56D464F084 , REFERENCE_B30F0E56D464F084 , RUST_2E4C2107676A4D92 , REFERENCE_2E4C2107676A4D92 , RUST_5E5D03D0032CE2B7 , REFERENCE_5E5D03D0032CE2B7 , NATIVE_2F4DD2DA78667591 , RUST_2F4DD2DA78667591 , REFERENCE_2F4DD2DA78667591 , NATIVE_ABA1B3D0C536E81A , RUST_ABA1B3D0C536E81A , REFERENCE_ABA1B3D0C536E81A , NATIVE_1E685EFE9C227A07 , RUST_1E685EFE9C227A07 , REFERENCE_1E685EFE9C227A07 , NATIVE_77B8CE678D2B3718 , RUST_77B8CE678D2B3718 , REFERENCE_77B8CE678D2B3718 , NATIVE_6F1C4E5F1D35736B , RUST_6F1C4E5F1D35736B , REFERENCE_6F1C4E5F1D35736B , NATIVE_98E408AF08C11D31 , RUST_98E408AF08C11D31 , REFERENCE_98E408AF08C11D31 , NATIVE_027AD77BA487B416 , RUST_027AD77BA487B416 , REFERENCE_027AD77BA487B416 , NATIVE_D20268272028456B , RUST_D20268272028456B , REFERENCE_D20268272028456B , RUST_369BA717245A793A , REFERENCE_369BA717245A793A , NATIVE_24F9BED1F044BD1A , RUST_24F9BED1F044BD1A , REFERENCE_24F9BED1F044BD1A , RUST_ECC49BC778412BC1 , REFERENCE_ECC49BC778412BC1 , RUST_9557FE3670BEC9AB , REFERENCE_9557FE3670BEC9AB , NATIVE_12B15FDC5698AE5E , RUST_12B15FDC5698AE5E , REFERENCE_12B15FDC5698AE5E , NATIVE_606589C0089F1A82 , RUST_606589C0089F1A82 , REFERENCE_606589C0089F1A82 , NATIVE_8C99DB046FEF9688 , RUST_8C99DB046FEF9688 , REFERENCE_8C99DB046FEF9688] , } , } ,);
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
