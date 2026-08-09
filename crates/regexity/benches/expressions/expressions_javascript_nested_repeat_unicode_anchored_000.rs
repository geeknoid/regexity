//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(^.+[\\\\/]node_modules[\\\\/](?:@[^\\\\/]+[\\\\/])?[^\\\\/]+)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(^.+[\\\\/]node_modules[\\\\/](?:@[^\\\\/]+[\\\\/])?[^\\\\/]+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(^.*\\/node_modules\\/(@[^/]*\\/)?[^/]+)(\\/.*$)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(^.*\\/node_modules\\/(@[^/]*\\/)?[^/]+)(\\/.*$)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(\\.[^.]+?)(?:\\?|(?: \\+ \\d+ modules?)?$)",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(\\.[^.]+?)(?:\\?|(?: \\+ \\d+ modules?)?$)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(.+)[/\\\\][^/\\\\]+?(?:\\?|(?: \\+ \\d+ modules?)?$)",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(.+)[/\\\\][^/\\\\]+?(?:\\?|(?: \\+ \\d+ modules?)?$)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(^|&)([^=&]*=)?[^&]+", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(^|&)([^=&]*=)?[^&]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(.+?(?:[\\\\/]\\.yarn[\\\\/]unplugged[\\\\/][^\\\\/]+)?[\\\\/]node_modules[\\\\/])",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(.+?(?:[\\\\/]\\.yarn[\\\\/]unplugged[\\\\/][^\\\\/]+)?[\\\\/]node_modules[\\\\/])",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^([-#/*\\\\\\w]+(\\[[\\da-z_-]+\\])?)\\s*",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^([-#/*\\\\\\w]+(\\[[\\da-z_-]+\\])?)\\s*",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\s*(?:\\/?\\*)?(\\s*))", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\s*(?:\\/?\\*)?(\\s*))", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(.*Firefox\\/)(.*?)( .*?)?$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(.*Firefox\\/)(.*?)( .*?)?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^((@[^/\\s]+\\/){0,1}([^/\\s.~]+[^/\\s]*)){1}(@[^/\\s]+){0,1}",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^((@[^/\\s]+\\/){0,1}([^/\\s.~]+[^/\\s]*)){1}(@[^/\\s]+){0,1}",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^((?:@[^/]+\\/)?[^/]+)(\\/.*)?",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^((?:@[^/]+\\/)?[^/]+)(\\/.*)?", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?<value>[-+]?(?:\\d*\\.)?\\d+)(?<unit>[a-z]+|%)?$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?<value>[-+]?(?:\\d*\\.)?\\d+)(?<unit>[a-z]+|%)?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(-?\\d+)\\.\\.(-?\\d+)(?:\\.\\.(-?\\d+))?$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(-?\\d+)\\.\\.(-?\\d+)(?:\\.\\.(-?\\d+))?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(-?(?:\\d+)?\\.?\\d+) *(milliseconds?|msecs?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w|years?|yrs?|y)?$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(-?(?:\\d+)?\\.?\\d+) *(milliseconds?|msecs?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w|years?|yrs?|y)?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(\\/(?:[^/]+\\/)*?(?:\\$\\$virtual|__virtual__))((?:\\/((?:[^/]+-)?[a-f0-9]+)(?:\\/([^/]+))?)?((?:\\/.*)?))$",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(\\/(?:[^/]+\\/)*?(?:\\$\\$virtual|__virtual__))((?:\\/((?:[^/]+-)?[a-f0-9]+)(?:\\/([^/]+))?)?((?:\\/.*)?))$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^([\\w./:@\\\\^{|}-]+)(=(.*))?$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^([\\w./:@\\\\^{|}-]+)(=(.*))?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(\\d{4,})(-\\d+)?\\.md$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(\\d{4,})(-\\d+)?\\.md$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(\\d+)(\\.\\d+)?px$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(\\d+)(\\.\\d+)?px$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(\\w+)(?::(\\w+))?(?::(\\w+))?$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(\\w+)(?::(\\w+))?(?::(\\w+))?$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(\\w+)(?::\\w+)?(?::\\w+)?$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(\\w+)(?::\\w+)?(?::\\w+)?$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^((?:'(?:\\\\'|.)*?'|\"(?:\\\\\"|.)*?\"|\\([^)]*\\)|[^};])+)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^((?:'(?:\\\\'|.)*?'|\"(?:\\\\\"|.)*?\"|\\([^)]*\\)|[^};])+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(.*?)(?::(\\d+))?$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(.*?)(?::(\\d+))?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(.*?):(\\d+):?(\\d+)?$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(.*?):(\\d+):?(\\d+)?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(.*)-(expected|actual|diff|previous)(\\.[^.]+)?$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(.*)-(expected|actual|diff|previous)(\\.[^.]+)?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(-*)((?:no-)+)?(.*)$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(-*)((?:no-)+)?(.*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^([+-]?)(\\d*)(?:\\.(\\d*))?%$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([+-]?)(\\d*)(?:\\.(\\d*))?%$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^([\\^~]?)[0-9]+(?:\\.[0-9]+){0,2}(?:-\\S+)?$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^([\\^~]?)[0-9]+(?:\\.[0-9]+){0,2}(?:-\\S+)?$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^((?:[\\^~]|>=?)?)([0-9]+)(\\.[0-9]+)(\\.[0-9]+)((?:-\\S+)?)$",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^((?:[\\^~]|>=?)?)([0-9]+)(\\.[0-9]+)(\\.[0-9]+)((?:-\\S+)?)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(text\\/.*?|application\\/(json|(x-)?javascript|xml.*?|ecmascript|graphql|x-www-form-urlencoded)|image\\/svg(\\+xml)?|application\\/.*?(\\+json|\\+xml))(;\\s*charset=.*)?$",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(text\\/.*?|application\\/(json|(x-)?javascript|xml.*?|ecmascript|graphql|x-www-form-urlencoded)|image\\/svg(\\+xml)?|application\\/.*?(\\+json|\\+xml))(;\\s*charset=.*)?$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(eslint(?:-env|-enable|-disable(?:(?:-next)?-line)?)?|exported|globals?)(?:\\s|$)",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(eslint(?:-env|-enable|-disable(?:(?:-next)?-line)?)?|exported|globals?)(?:\\s|$)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(normal|(\\d+(?:\\.\\d+)?)(px|em|%)?)$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(normal|(\\d+(?:\\.\\d+)?)(px|em|%)?)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2887usize,
        id: "ccfa31fb1478db0d",
        pattern: "(^.+[\\\\/]node_modules[\\\\/](?:@[^\\\\/]+[\\\\/])?[^\\\\/]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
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
        index: 2886usize,
        id: "5b19855f45265d0c",
        pattern: "(^.*\\/node_modules\\/(@[^/]*\\/)?[^/]+)(\\/.*$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-pnpm/sources/PnpmLinker.ts",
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
        index: 2622usize,
        id: "9384bcd99a1c418a",
        pattern: "(\\.[^.]+?)(?:\\?|(?: \\+ \\d+ modules?)?$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsFactoryPlugin.js",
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
        index: 705usize,
        id: "3fdc70f50412edc1",
        pattern: "(.+)[/\\\\][^/\\\\]+?(?:\\?|(?: \\+ \\d+ modules?)?$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsFactoryPlugin.js",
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
        index: 2929usize,
        id: "b49cac0b505d6b69",
        pattern: "(^|&)([^=&]*=)?[^&]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/buildFullPath.js",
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
        index: 749usize,
        id: "74ceaefb9f94aac1",
        pattern: "(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 8926usize,
        id: "bc202bdb440b6cfb",
        pattern: "^(.+?(?:[\\\\/]\\.yarn[\\\\/]unplugged[\\\\/][^\\\\/]+)?[\\\\/]node_modules[\\\\/])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 9631usize,
        id: "2a4e9f0fef3fa9f5",
        pattern: "^([-#/*\\\\\\w]+(\\[[\\da-z_-]+\\])?)\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-styles.ts",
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
        index: 10024usize,
        id: "de3aab4c507cc654",
        pattern: "^(\\s*(?:\\/?\\*)?(\\s*))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 8900usize,
        id: "e4797ab813ac204b",
        pattern: "^(.*Firefox\\/)(.*?)( .*?)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 8792usize,
        id: "ee3484ac043a02b0",
        pattern: "^((@[^/\\s]+\\/){0,1}([^/\\s.~]+[^/\\s]*)){1}(@[^/\\s]+){0,1}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/package-manager/src/validateModuleSpecifier.js",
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
        index: 8772usize,
        id: "462968acf93e2347",
        pattern: "^((?:@[^/]+\\/)?[^/]+)(\\/.*)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-compat/extra/resolve/normalize-options.js",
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
        index: 9460usize,
        id: "a624d63dfa6f0ac0",
        pattern: "^(?<value>[-+]?(?:\\d*\\.)?\\d+)(?<unit>[a-z]+|%)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/dimensions.ts",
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
        index: 8831usize,
        id: "3fcb82caf2e31616",
        pattern: "^(-?\\d+)\\.\\.(-?\\d+)(?:\\.\\.(-?\\d+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/brace-expansion.ts",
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
        index: 8826usize,
        id: "7b2c4daadfbcccd4",
        pattern: "^(-?(?:\\d+)?\\.?\\d+) *(milliseconds?|msecs?|ms|seconds?|secs?|s|minutes?|mins?|m|hours?|hrs?|h|days?|d|weeks?|w|years?|yrs?|y)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io/client-dist/socket.io.js",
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
        index: 9903usize,
        id: "cdd000aaed3b08fa",
        pattern: "^(\\/(?:[^/]+\\/)*?(?:\\$\\$virtual|__virtual__))((?:\\/((?:[^/]+-)?[a-f0-9]+)(?:\\/([^/]+))?)?((?:\\/.*)?))$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.pnp.loader.mjs",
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
        index: 9745usize,
        id: "000786b1571540ce",
        pattern: "^([\\w./:@\\\\^{|}-]+)(=(.*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/cli/run/commandPlugins.ts",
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
        index: 10005usize,
        id: "0475ddf342d5e42f",
        pattern: "^(\\d{4,})(-\\d+)?\\.md$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/lint-changelog.js",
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
        index: 9960usize,
        id: "ea1e4b7e3c7b1fd8",
        pattern: "^(\\d+)(\\.\\d+)?px$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/src/helpers/helpers.dom.ts",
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
        index: 10069usize,
        id: "f1a771a0f773adda",
        pattern: "^(\\w+)(?::(\\w+))?(?::(\\w+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 10070usize,
        id: "ebe549844cfdcf14",
        pattern: "^(\\w+)(?::\\w+)?(?::\\w+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 8766usize,
        id: "74ca67b9b8d602f6",
        pattern: "^((?:'(?:\\\\'|.)*?'|\"(?:\\\\\"|.)*?\"|\\([^)]*\\)|[^};])+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-styles.ts",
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
        index: 8879usize,
        id: "ad16ec5cf8878b46",
        pattern: "^(.*?)(?::(\\d+))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/socksProxy.ts",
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
        index: 8887usize,
        id: "5858ef9a32561915",
        pattern: "^(.*?):(\\d+):?(\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/util.ts",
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
        index: 8848usize,
        id: "2cb77c40e96cc2b7",
        pattern: "^(.*)-(expected|actual|diff|previous)(\\.[^.]+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/html-reporter/src/testResultView.tsx",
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
        index: 8823usize,
        id: "708e16d60716039d",
        pattern: "^(-*)((?:no-)+)?(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/completion.js",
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
        index: 9624usize,
        id: "bf44de639a8ac5c5",
        pattern: "^([+-]?)(\\d*)(?:\\.(\\d*))?%$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9720usize,
        id: "f2bfb65c4cd3b917",
        pattern: "^([\\^~]?)[0-9]+(?:\\.[0-9]+){0,2}(?:-\\S+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/suggestUtils.ts",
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
        index: 8775usize,
        id: "c5e4f9150f13b34c",
        pattern: "^((?:[\\^~]|>=?)?)([0-9]+)(\\.[0-9]+)(\\.[0-9]+)((?:-\\S+)?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-interactive-tools/sources/commands/upgrade-interactive.tsx",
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
        index: 10265usize,
        id: "7f23db767fbe1f09",
        pattern: "^(text\\/.*?|application\\/(json|(x-)?javascript|xml.*?|ecmascript|graphql|x-www-form-urlencoded)|image\\/svg(\\+xml)?|application\\/.*?(\\+json|\\+xml))(;\\s*charset=.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/mimeType.ts",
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
        index: 10136usize,
        id: "41b2ad926ee49f39",
        pattern: "^(eslint(?:-env|-enable|-disable(?:(?:-next)?-line)?)?|exported|globals?)(?:\\s|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/directives.js",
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
        index: 10234usize,
        id: "2558bb82d03d726c",
        pattern: "^(normal|(\\d+(?:\\.\\d+)?)(px|em|%)?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/chartjs/Chart.js/blob/cb02e1d207bd4c4c40b20c259017f85f26f1e30a/src/helpers/helpers.options.ts",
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
    fn setup_native_ccfa31fb1478db0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCFA31FB1478DB0D,
        GROUP_NAME,
        "count_javascript_node_modules_ccfa31fb1478db0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccfa31fb1478db0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccfa31fb1478db0d)]
    fn native_ccfa31fb1478db0d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccfa31fb1478db0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccfa31fb1478db0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCFA31FB1478DB0D,
        GROUP_NAME,
        "count_rust_node_modules_ccfa31fb1478db0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccfa31fb1478db0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccfa31fb1478db0d)]
    fn rust_ccfa31fb1478db0d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccfa31fb1478db0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccfa31fb1478db0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCFA31FB1478DB0D,
        GROUP_NAME,
        "count_rust_node_modules_ccfa31fb1478db0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccfa31fb1478db0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccfa31fb1478db0d)]
    fn reference_ccfa31fb1478db0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccfa31fb1478db0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b19855f45265d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B19855F45265D0C,
        GROUP_NAME,
        "count_javascript_node_modules_5b19855f45265d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b19855f45265d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b19855f45265d0c)]
    fn native_5b19855f45265d0c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b19855f45265d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b19855f45265d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B19855F45265D0C,
        GROUP_NAME,
        "count_rust_node_modules_5b19855f45265d0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b19855f45265d0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b19855f45265d0c)]
    fn rust_5b19855f45265d0c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b19855f45265d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b19855f45265d0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B19855F45265D0C,
        GROUP_NAME,
        "count_rust_node_modules_5b19855f45265d0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b19855f45265d0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b19855f45265d0c)]
    fn reference_5b19855f45265d0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b19855f45265d0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9384bcd99a1c418a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9384BCD99A1C418A,
        GROUP_NAME,
        "count_javascript_d_modules_9384bcd99a1c418a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9384bcd99a1c418a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9384bcd99a1c418a)]
    fn native_9384bcd99a1c418a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9384bcd99a1c418a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9384bcd99a1c418a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9384BCD99A1C418A,
        GROUP_NAME,
        "count_rust_d_modules_9384bcd99a1c418a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9384bcd99a1c418a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9384bcd99a1c418a)]
    fn rust_9384bcd99a1c418a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9384bcd99a1c418a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9384bcd99a1c418a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9384BCD99A1C418A,
        GROUP_NAME,
        "count_rust_d_modules_9384bcd99a1c418a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9384bcd99a1c418a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9384bcd99a1c418a)]
    fn reference_9384bcd99a1c418a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9384bcd99a1c418a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fdc70f50412edc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FDC70F50412EDC1,
        GROUP_NAME,
        "count_javascript_d_modules_3fdc70f50412edc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fdc70f50412edc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fdc70f50412edc1)]
    fn native_3fdc70f50412edc1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fdc70f50412edc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fdc70f50412edc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FDC70F50412EDC1,
        GROUP_NAME,
        "count_rust_d_modules_3fdc70f50412edc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fdc70f50412edc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fdc70f50412edc1)]
    fn rust_3fdc70f50412edc1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fdc70f50412edc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fdc70f50412edc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FDC70F50412EDC1,
        GROUP_NAME,
        "count_rust_d_modules_3fdc70f50412edc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fdc70f50412edc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fdc70f50412edc1)]
    fn reference_3fdc70f50412edc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fdc70f50412edc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b49cac0b505d6b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B49CAC0B505D6B69,
        GROUP_NAME,
        "count_rust_pattern_b49cac0b505d6b69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b49cac0b505d6b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b49cac0b505d6b69)]
    fn rust_b49cac0b505d6b69(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b49cac0b505d6b69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b49cac0b505d6b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B49CAC0B505D6B69,
        GROUP_NAME,
        "count_rust_pattern_b49cac0b505d6b69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b49cac0b505d6b69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b49cac0b505d6b69)]
    fn reference_b49cac0b505d6b69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b49cac0b505d6b69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74ceaefb9f94aac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74CEAEFB9F94AAC1,
        GROUP_NAME,
        "count_javascript_0_1_9_d_74ceaefb9f94aac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::space_run(args = (8usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::alternating(args = (10usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74ceaefb9f94aac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74ceaefb9f94aac1)]
    fn native_74ceaefb9f94aac1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74ceaefb9f94aac1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74ceaefb9f94aac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74CEAEFB9F94AAC1,
        GROUP_NAME,
        "count_rust_0_1_9_d_74ceaefb9f94aac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74ceaefb9f94aac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74ceaefb9f94aac1)]
    fn rust_74ceaefb9f94aac1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74ceaefb9f94aac1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74ceaefb9f94aac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74CEAEFB9F94AAC1,
        GROUP_NAME,
        "count_rust_0_1_9_d_74ceaefb9f94aac1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74ceaefb9f94aac1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74ceaefb9f94aac1)]
    fn reference_74ceaefb9f94aac1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74ceaefb9f94aac1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc202bdb440b6cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC202BDB440B6CFB,
        GROUP_NAME,
        "count_javascript_yarn_unplugged_node_modules_bc202bdb440b6cfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc202bdb440b6cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc202bdb440b6cfb)]
    fn native_bc202bdb440b6cfb(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc202bdb440b6cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc202bdb440b6cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC202BDB440B6CFB,
        GROUP_NAME,
        "count_rust_yarn_unplugged_node_modules_bc202bdb440b6cfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc202bdb440b6cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc202bdb440b6cfb)]
    fn rust_bc202bdb440b6cfb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc202bdb440b6cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc202bdb440b6cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC202BDB440B6CFB,
        GROUP_NAME,
        "count_rust_yarn_unplugged_node_modules_bc202bdb440b6cfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc202bdb440b6cfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc202bdb440b6cfb)]
    fn reference_bc202bdb440b6cfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc202bdb440b6cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a4e9f0fef3fa9f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A4E9F0FEF3FA9F5,
        GROUP_NAME,
        "count_javascript_w_da_z_s_2a4e9f0fef3fa9f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a4e9f0fef3fa9f5)]
    fn native_2a4e9f0fef3fa9f5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a4e9f0fef3fa9f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a4e9f0fef3fa9f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A4E9F0FEF3FA9F5,
        GROUP_NAME,
        "count_rust_w_da_z_s_2a4e9f0fef3fa9f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a4e9f0fef3fa9f5)]
    fn rust_2a4e9f0fef3fa9f5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a4e9f0fef3fa9f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a4e9f0fef3fa9f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A4E9F0FEF3FA9F5,
        GROUP_NAME,
        "count_rust_w_da_z_s_2a4e9f0fef3fa9f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a4e9f0fef3fa9f5)]
    fn reference_2a4e9f0fef3fa9f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a4e9f0fef3fa9f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de3aab4c507cc654(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE3AAB4C507CC654,
        GROUP_NAME,
        "count_javascript_s_s_de3aab4c507cc654"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::space_run(args = (8usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::alternating(args = (10usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de3aab4c507cc654)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de3aab4c507cc654)]
    fn native_de3aab4c507cc654(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de3aab4c507cc654"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de3aab4c507cc654(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DE3AAB4C507CC654, GROUP_NAME, "count_rust_s_s_de3aab4c507cc654")]
    #[bench::empty(args = (0usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de3aab4c507cc654)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de3aab4c507cc654)]
    fn rust_de3aab4c507cc654(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de3aab4c507cc654"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de3aab4c507cc654(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE3AAB4C507CC654,
        GROUP_NAME,
        "count_rust_s_s_de3aab4c507cc654"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de3aab4c507cc654)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de3aab4c507cc654)]
    fn reference_de3aab4c507cc654(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de3aab4c507cc654"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4797ab813ac204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4797AB813AC204B,
        GROUP_NAME,
        "count_javascript_firefox_e4797ab813ac204b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4797ab813ac204b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4797ab813ac204b)]
    fn native_e4797ab813ac204b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4797ab813ac204b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4797ab813ac204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4797AB813AC204B,
        GROUP_NAME,
        "count_rust_firefox_e4797ab813ac204b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4797ab813ac204b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4797ab813ac204b)]
    fn rust_e4797ab813ac204b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4797ab813ac204b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4797ab813ac204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4797AB813AC204B,
        GROUP_NAME,
        "count_rust_firefox_e4797ab813ac204b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4797ab813ac204b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4797ab813ac204b)]
    fn reference_e4797ab813ac204b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4797ab813ac204b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee3484ac043a02b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE3484AC043A02B0,
        GROUP_NAME,
        "count_javascript_s_0_1_s_ee3484ac043a02b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee3484ac043a02b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee3484ac043a02b0)]
    fn native_ee3484ac043a02b0(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee3484ac043a02b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee3484ac043a02b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE3484AC043A02B0,
        GROUP_NAME,
        "count_rust_s_0_1_s_ee3484ac043a02b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee3484ac043a02b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee3484ac043a02b0)]
    fn rust_ee3484ac043a02b0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee3484ac043a02b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee3484ac043a02b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE3484AC043A02B0,
        GROUP_NAME,
        "count_rust_s_0_1_s_ee3484ac043a02b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee3484ac043a02b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee3484ac043a02b0)]
    fn reference_ee3484ac043a02b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee3484ac043a02b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_462968acf93e2347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_462968ACF93E2347,
        GROUP_NAME,
        "count_javascript_pattern_462968acf93e2347"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_462968acf93e2347)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_462968acf93e2347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_462968acf93e2347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_462968acf93e2347)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_462968acf93e2347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_462968acf93e2347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_462968acf93e2347)]
    #[bench::zero_run(args = (7usize), setup = setup_native_462968acf93e2347)]
    #[bench::space_run(args = (8usize), setup = setup_native_462968acf93e2347)]
    #[bench::newline_run(args = (9usize), setup = setup_native_462968acf93e2347)]
    #[bench::alternating(args = (10usize), setup = setup_native_462968acf93e2347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_462968acf93e2347)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_462968acf93e2347)]
    fn native_462968acf93e2347(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_462968acf93e2347"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_462968acf93e2347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_462968ACF93E2347,
        GROUP_NAME,
        "count_rust_pattern_462968acf93e2347"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_462968acf93e2347)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_462968acf93e2347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_462968acf93e2347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_462968acf93e2347)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_462968acf93e2347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_462968acf93e2347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_462968acf93e2347)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_462968acf93e2347)]
    #[bench::space_run(args = (8usize), setup = setup_rust_462968acf93e2347)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_462968acf93e2347)]
    #[bench::alternating(args = (10usize), setup = setup_rust_462968acf93e2347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_462968acf93e2347)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_462968acf93e2347)]
    fn rust_462968acf93e2347(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_462968acf93e2347"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_462968acf93e2347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_462968ACF93E2347,
        GROUP_NAME,
        "count_rust_pattern_462968acf93e2347"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_462968acf93e2347)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_462968acf93e2347)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_462968acf93e2347)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_462968acf93e2347)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_462968acf93e2347)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_462968acf93e2347)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_462968acf93e2347)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_462968acf93e2347)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_462968acf93e2347)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_462968acf93e2347)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_462968acf93e2347)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_462968acf93e2347)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_462968acf93e2347)]
    fn reference_462968acf93e2347(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_462968acf93e2347"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a624d63dfa6f0ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A624D63DFA6F0AC0,
        GROUP_NAME,
        "count_javascript_value_d_d_unit_a624d63dfa6f0ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a624d63dfa6f0ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a624d63dfa6f0ac0)]
    fn native_a624d63dfa6f0ac0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a624d63dfa6f0ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a624d63dfa6f0ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A624D63DFA6F0AC0,
        GROUP_NAME,
        "count_rust_value_d_d_unit_a624d63dfa6f0ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a624d63dfa6f0ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a624d63dfa6f0ac0)]
    fn rust_a624d63dfa6f0ac0(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a624d63dfa6f0ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a624d63dfa6f0ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A624D63DFA6F0AC0,
        GROUP_NAME,
        "count_rust_value_d_d_unit_a624d63dfa6f0ac0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a624d63dfa6f0ac0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a624d63dfa6f0ac0)]
    fn reference_a624d63dfa6f0ac0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a624d63dfa6f0ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fcb82caf2e31616(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FCB82CAF2E31616,
        GROUP_NAME,
        "count_javascript_d_d_d_3fcb82caf2e31616"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fcb82caf2e31616)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fcb82caf2e31616)]
    fn native_3fcb82caf2e31616(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fcb82caf2e31616"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fcb82caf2e31616(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3FCB82CAF2E31616, GROUP_NAME, "count_rust_d_d_d_3fcb82caf2e31616")]
    #[bench::empty(args = (0usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fcb82caf2e31616)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fcb82caf2e31616)]
    fn rust_3fcb82caf2e31616(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fcb82caf2e31616"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fcb82caf2e31616(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FCB82CAF2E31616,
        GROUP_NAME,
        "count_rust_d_d_d_3fcb82caf2e31616"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fcb82caf2e31616)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fcb82caf2e31616)]
    fn reference_3fcb82caf2e31616(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fcb82caf2e31616"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b2c4daadfbcccd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B2C4DAADFBCCCD4,
        GROUP_NAME,
        "count_javascript_d_d_milliseconds_msecs_7b2c4daadfbcccd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b2c4daadfbcccd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b2c4daadfbcccd4)]
    fn native_7b2c4daadfbcccd4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b2c4daadfbcccd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b2c4daadfbcccd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B2C4DAADFBCCCD4,
        GROUP_NAME,
        "count_rust_d_d_milliseconds_msecs_7b2c4daadfbcccd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b2c4daadfbcccd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b2c4daadfbcccd4)]
    fn rust_7b2c4daadfbcccd4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b2c4daadfbcccd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b2c4daadfbcccd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B2C4DAADFBCCCD4,
        GROUP_NAME,
        "count_rust_d_d_milliseconds_msecs_7b2c4daadfbcccd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b2c4daadfbcccd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b2c4daadfbcccd4)]
    fn reference_7b2c4daadfbcccd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b2c4daadfbcccd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdd000aaed3b08fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDD000AAED3B08FA,
        GROUP_NAME,
        "count_javascript_virtual_virtual_a_f0_cdd000aaed3b08fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdd000aaed3b08fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdd000aaed3b08fa)]
    fn native_cdd000aaed3b08fa(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdd000aaed3b08fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdd000aaed3b08fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDD000AAED3B08FA,
        GROUP_NAME,
        "count_rust_virtual_virtual_a_f0_cdd000aaed3b08fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdd000aaed3b08fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdd000aaed3b08fa)]
    fn rust_cdd000aaed3b08fa(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdd000aaed3b08fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdd000aaed3b08fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDD000AAED3B08FA,
        GROUP_NAME,
        "count_rust_virtual_virtual_a_f0_cdd000aaed3b08fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdd000aaed3b08fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdd000aaed3b08fa)]
    fn reference_cdd000aaed3b08fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdd000aaed3b08fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_000786b1571540ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_000786B1571540CE,
        GROUP_NAME,
        "count_javascript_w_000786b1571540ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_000786b1571540ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_000786b1571540ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_000786b1571540ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_000786b1571540ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_000786b1571540ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_000786b1571540ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_000786b1571540ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_000786b1571540ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_000786b1571540ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_000786b1571540ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_000786b1571540ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_000786b1571540ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_000786b1571540ce)]
    fn native_000786b1571540ce(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_000786b1571540ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_000786b1571540ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_000786B1571540CE, GROUP_NAME, "count_rust_w_000786b1571540ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_000786b1571540ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_000786b1571540ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_000786b1571540ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_000786b1571540ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_000786b1571540ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_000786b1571540ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_000786b1571540ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_000786b1571540ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_000786b1571540ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_000786b1571540ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_000786b1571540ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_000786b1571540ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_000786b1571540ce)]
    fn rust_000786b1571540ce(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_000786b1571540ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_000786b1571540ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_000786B1571540CE,
        GROUP_NAME,
        "count_rust_w_000786b1571540ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_000786b1571540ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_000786b1571540ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_000786b1571540ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_000786b1571540ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_000786b1571540ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_000786b1571540ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_000786b1571540ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_000786b1571540ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_000786b1571540ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_000786b1571540ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_000786b1571540ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_000786b1571540ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_000786b1571540ce)]
    fn reference_000786b1571540ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_000786b1571540ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0475ddf342d5e42f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0475DDF342D5E42F,
        GROUP_NAME,
        "count_javascript_d_4_d_md_0475ddf342d5e42f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0475ddf342d5e42f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0475ddf342d5e42f)]
    fn native_0475ddf342d5e42f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0475ddf342d5e42f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0475ddf342d5e42f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0475DDF342D5E42F,
        GROUP_NAME,
        "count_rust_d_4_d_md_0475ddf342d5e42f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0475ddf342d5e42f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0475ddf342d5e42f)]
    fn rust_0475ddf342d5e42f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0475ddf342d5e42f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0475ddf342d5e42f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0475DDF342D5E42F,
        GROUP_NAME,
        "count_rust_d_4_d_md_0475ddf342d5e42f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0475ddf342d5e42f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0475ddf342d5e42f)]
    fn reference_0475ddf342d5e42f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0475ddf342d5e42f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea1e4b7e3c7b1fd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA1E4B7E3C7B1FD8,
        GROUP_NAME,
        "count_javascript_d_d_px_ea1e4b7e3c7b1fd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea1e4b7e3c7b1fd8)]
    fn native_ea1e4b7e3c7b1fd8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea1e4b7e3c7b1fd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea1e4b7e3c7b1fd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA1E4B7E3C7B1FD8,
        GROUP_NAME,
        "count_rust_d_d_px_ea1e4b7e3c7b1fd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea1e4b7e3c7b1fd8)]
    fn rust_ea1e4b7e3c7b1fd8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea1e4b7e3c7b1fd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea1e4b7e3c7b1fd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA1E4B7E3C7B1FD8,
        GROUP_NAME,
        "count_rust_d_d_px_ea1e4b7e3c7b1fd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea1e4b7e3c7b1fd8)]
    fn reference_ea1e4b7e3c7b1fd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea1e4b7e3c7b1fd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1a771a0f773adda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1A771A0F773ADDA,
        GROUP_NAME,
        "count_javascript_w_w_w_f1a771a0f773adda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1a771a0f773adda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1a771a0f773adda)]
    fn native_f1a771a0f773adda(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1a771a0f773adda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1a771a0f773adda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F1A771A0F773ADDA, GROUP_NAME, "count_rust_w_w_w_f1a771a0f773adda")]
    #[bench::empty(args = (0usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1a771a0f773adda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1a771a0f773adda)]
    fn rust_f1a771a0f773adda(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1a771a0f773adda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1a771a0f773adda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1A771A0F773ADDA,
        GROUP_NAME,
        "count_rust_w_w_w_f1a771a0f773adda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1a771a0f773adda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1a771a0f773adda)]
    fn reference_f1a771a0f773adda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1a771a0f773adda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebe549844cfdcf14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBE549844CFDCF14,
        GROUP_NAME,
        "count_javascript_w_w_w_ebe549844cfdcf14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebe549844cfdcf14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebe549844cfdcf14)]
    fn native_ebe549844cfdcf14(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebe549844cfdcf14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebe549844cfdcf14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBE549844CFDCF14, GROUP_NAME, "count_rust_w_w_w_ebe549844cfdcf14")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebe549844cfdcf14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebe549844cfdcf14)]
    fn rust_ebe549844cfdcf14(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebe549844cfdcf14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebe549844cfdcf14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBE549844CFDCF14,
        GROUP_NAME,
        "count_rust_w_w_w_ebe549844cfdcf14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebe549844cfdcf14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebe549844cfdcf14)]
    fn reference_ebe549844cfdcf14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebe549844cfdcf14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74ca67b9b8d602f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74CA67B9B8D602F6,
        GROUP_NAME,
        "count_javascript_pattern_74ca67b9b8d602f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74ca67b9b8d602f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74ca67b9b8d602f6)]
    fn native_74ca67b9b8d602f6(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74ca67b9b8d602f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74ca67b9b8d602f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74CA67B9B8D602F6,
        GROUP_NAME,
        "count_rust_pattern_74ca67b9b8d602f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74ca67b9b8d602f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74ca67b9b8d602f6)]
    fn rust_74ca67b9b8d602f6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74ca67b9b8d602f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74ca67b9b8d602f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74CA67B9B8D602F6,
        GROUP_NAME,
        "count_rust_pattern_74ca67b9b8d602f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74ca67b9b8d602f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74ca67b9b8d602f6)]
    fn reference_74ca67b9b8d602f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74ca67b9b8d602f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad16ec5cf8878b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD16EC5CF8878B46,
        GROUP_NAME,
        "count_javascript_d_ad16ec5cf8878b46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad16ec5cf8878b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad16ec5cf8878b46)]
    fn native_ad16ec5cf8878b46(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad16ec5cf8878b46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad16ec5cf8878b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD16EC5CF8878B46, GROUP_NAME, "count_rust_d_ad16ec5cf8878b46")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad16ec5cf8878b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad16ec5cf8878b46)]
    fn rust_ad16ec5cf8878b46(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad16ec5cf8878b46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad16ec5cf8878b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD16EC5CF8878B46,
        GROUP_NAME,
        "count_rust_d_ad16ec5cf8878b46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad16ec5cf8878b46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad16ec5cf8878b46)]
    fn reference_ad16ec5cf8878b46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad16ec5cf8878b46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5858ef9a32561915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5858EF9A32561915,
        GROUP_NAME,
        "count_javascript_d_d_5858ef9a32561915"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5858ef9a32561915)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5858ef9a32561915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5858ef9a32561915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5858ef9a32561915)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5858ef9a32561915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5858ef9a32561915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5858ef9a32561915)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5858ef9a32561915)]
    #[bench::space_run(args = (8usize), setup = setup_native_5858ef9a32561915)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5858ef9a32561915)]
    #[bench::alternating(args = (10usize), setup = setup_native_5858ef9a32561915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5858ef9a32561915)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5858ef9a32561915)]
    fn native_5858ef9a32561915(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5858ef9a32561915"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5858ef9a32561915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5858EF9A32561915, GROUP_NAME, "count_rust_d_d_5858ef9a32561915")]
    #[bench::empty(args = (0usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5858ef9a32561915)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5858ef9a32561915)]
    fn rust_5858ef9a32561915(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5858ef9a32561915"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5858ef9a32561915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5858EF9A32561915,
        GROUP_NAME,
        "count_rust_d_d_5858ef9a32561915"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5858ef9a32561915)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5858ef9a32561915)]
    fn reference_5858ef9a32561915(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5858ef9a32561915"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cb77c40e96cc2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CB77C40E96CC2B7,
        GROUP_NAME,
        "count_javascript_expected_actual_diff_previou_2cb77c40e96cc2b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cb77c40e96cc2b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cb77c40e96cc2b7)]
    fn native_2cb77c40e96cc2b7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cb77c40e96cc2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cb77c40e96cc2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CB77C40E96CC2B7,
        GROUP_NAME,
        "count_rust_expected_actual_diff_previou_2cb77c40e96cc2b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cb77c40e96cc2b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cb77c40e96cc2b7)]
    fn rust_2cb77c40e96cc2b7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cb77c40e96cc2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cb77c40e96cc2b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CB77C40E96CC2B7,
        GROUP_NAME,
        "count_rust_expected_actual_diff_previou_2cb77c40e96cc2b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cb77c40e96cc2b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cb77c40e96cc2b7)]
    fn reference_2cb77c40e96cc2b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cb77c40e96cc2b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_708e16d60716039d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_708E16D60716039D,
        GROUP_NAME,
        "count_javascript_no_708e16d60716039d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_708e16d60716039d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_708e16d60716039d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_708e16d60716039d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_708e16d60716039d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_708e16d60716039d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_708e16d60716039d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_708e16d60716039d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_708e16d60716039d)]
    #[bench::space_run(args = (8usize), setup = setup_native_708e16d60716039d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_708e16d60716039d)]
    #[bench::alternating(args = (10usize), setup = setup_native_708e16d60716039d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_708e16d60716039d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_708e16d60716039d)]
    fn native_708e16d60716039d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_708e16d60716039d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_708e16d60716039d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_708E16D60716039D, GROUP_NAME, "count_rust_no_708e16d60716039d")]
    #[bench::empty(args = (0usize), setup = setup_rust_708e16d60716039d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_708e16d60716039d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_708e16d60716039d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_708e16d60716039d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_708e16d60716039d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_708e16d60716039d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_708e16d60716039d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_708e16d60716039d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_708e16d60716039d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_708e16d60716039d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_708e16d60716039d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_708e16d60716039d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_708e16d60716039d)]
    fn rust_708e16d60716039d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_708e16d60716039d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_708e16d60716039d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_708E16D60716039D,
        GROUP_NAME,
        "count_rust_no_708e16d60716039d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_708e16d60716039d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_708e16d60716039d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_708e16d60716039d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_708e16d60716039d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_708e16d60716039d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_708e16d60716039d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_708e16d60716039d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_708e16d60716039d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_708e16d60716039d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_708e16d60716039d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_708e16d60716039d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_708e16d60716039d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_708e16d60716039d)]
    fn reference_708e16d60716039d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_708e16d60716039d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf44de639a8ac5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF44DE639A8AC5C5,
        GROUP_NAME,
        "count_javascript_d_d_bf44de639a8ac5c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf44de639a8ac5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf44de639a8ac5c5)]
    fn native_bf44de639a8ac5c5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf44de639a8ac5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf44de639a8ac5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BF44DE639A8AC5C5, GROUP_NAME, "count_rust_d_d_bf44de639a8ac5c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf44de639a8ac5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf44de639a8ac5c5)]
    fn rust_bf44de639a8ac5c5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf44de639a8ac5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf44de639a8ac5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF44DE639A8AC5C5,
        GROUP_NAME,
        "count_rust_d_d_bf44de639a8ac5c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf44de639a8ac5c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf44de639a8ac5c5)]
    fn reference_bf44de639a8ac5c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf44de639a8ac5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f2bfb65c4cd3b917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2BFB65C4CD3B917,
        GROUP_NAME,
        "count_javascript_0_9_0_9_f2bfb65c4cd3b917"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2bfb65c4cd3b917)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2bfb65c4cd3b917)]
    fn native_f2bfb65c4cd3b917(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2bfb65c4cd3b917"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2bfb65c4cd3b917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2BFB65C4CD3B917,
        GROUP_NAME,
        "count_rust_0_9_0_9_f2bfb65c4cd3b917"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2bfb65c4cd3b917)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2bfb65c4cd3b917)]
    fn rust_f2bfb65c4cd3b917(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2bfb65c4cd3b917"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2bfb65c4cd3b917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2BFB65C4CD3B917,
        GROUP_NAME,
        "count_rust_0_9_0_9_f2bfb65c4cd3b917"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2bfb65c4cd3b917)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2bfb65c4cd3b917)]
    fn reference_f2bfb65c4cd3b917(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2bfb65c4cd3b917"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5e4f9150f13b34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5E4F9150F13B34C,
        GROUP_NAME,
        "count_javascript_0_9_0_9_c5e4f9150f13b34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5e4f9150f13b34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5e4f9150f13b34c)]
    fn native_c5e4f9150f13b34c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5e4f9150f13b34c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5e4f9150f13b34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5E4F9150F13B34C,
        GROUP_NAME,
        "count_rust_0_9_0_9_c5e4f9150f13b34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5e4f9150f13b34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5e4f9150f13b34c)]
    fn rust_c5e4f9150f13b34c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5e4f9150f13b34c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5e4f9150f13b34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5E4F9150F13B34C,
        GROUP_NAME,
        "count_rust_0_9_0_9_c5e4f9150f13b34c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5e4f9150f13b34c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5e4f9150f13b34c)]
    fn reference_c5e4f9150f13b34c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5e4f9150f13b34c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f23db767fbe1f09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F23DB767FBE1F09,
        GROUP_NAME,
        "count_javascript_text_application_json_x_7f23db767fbe1f09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f23db767fbe1f09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f23db767fbe1f09)]
    fn native_7f23db767fbe1f09(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f23db767fbe1f09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f23db767fbe1f09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F23DB767FBE1F09,
        GROUP_NAME,
        "count_rust_text_application_json_x_7f23db767fbe1f09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f23db767fbe1f09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f23db767fbe1f09)]
    fn rust_7f23db767fbe1f09(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f23db767fbe1f09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f23db767fbe1f09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F23DB767FBE1F09,
        GROUP_NAME,
        "count_rust_text_application_json_x_7f23db767fbe1f09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f23db767fbe1f09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f23db767fbe1f09)]
    fn reference_7f23db767fbe1f09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f23db767fbe1f09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41b2ad926ee49f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41B2AD926EE49F39,
        GROUP_NAME,
        "count_javascript_eslint_env_enable_disable_41b2ad926ee49f39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::space_run(args = (8usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::alternating(args = (10usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41b2ad926ee49f39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41b2ad926ee49f39)]
    fn native_41b2ad926ee49f39(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41b2ad926ee49f39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41b2ad926ee49f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41B2AD926EE49F39,
        GROUP_NAME,
        "count_rust_eslint_env_enable_disable_41b2ad926ee49f39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41b2ad926ee49f39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41b2ad926ee49f39)]
    fn rust_41b2ad926ee49f39(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41b2ad926ee49f39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41b2ad926ee49f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41B2AD926EE49F39,
        GROUP_NAME,
        "count_rust_eslint_env_enable_disable_41b2ad926ee49f39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41b2ad926ee49f39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41b2ad926ee49f39)]
    fn reference_41b2ad926ee49f39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41b2ad926ee49f39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2558bb82d03d726c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2558BB82D03D726C,
        GROUP_NAME,
        "count_javascript_normal_d_d_px_2558bb82d03d726c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2558bb82d03d726c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2558bb82d03d726c)]
    fn native_2558bb82d03d726c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2558bb82d03d726c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2558bb82d03d726c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2558BB82D03D726C,
        GROUP_NAME,
        "count_rust_normal_d_d_px_2558bb82d03d726c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2558bb82d03d726c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2558bb82d03d726c)]
    fn rust_2558bb82d03d726c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2558bb82d03d726c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2558bb82d03d726c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2558BB82D03D726C,
        GROUP_NAME,
        "count_rust_normal_d_d_px_2558bb82d03d726c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2558bb82d03d726c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2558bb82d03d726c)]
    fn reference_2558bb82d03d726c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2558bb82d03d726c"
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
                criterion::BenchmarkId::new(NATIVE_CCFA31FB1478DB0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccfa31fb1478db0d(regime);
                    bencher.iter(|| native_ccfa31fb1478db0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCFA31FB1478DB0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccfa31fb1478db0d(regime);
                    bencher.iter(|| rust_ccfa31fb1478db0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCFA31FB1478DB0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccfa31fb1478db0d(regime);
                    bencher.iter(|| reference_ccfa31fb1478db0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B19855F45265D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b19855f45265d0c(regime);
                    bencher.iter(|| native_5b19855f45265d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B19855F45265D0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b19855f45265d0c(regime);
                    bencher.iter(|| rust_5b19855f45265d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B19855F45265D0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b19855f45265d0c(regime);
                    bencher.iter(|| reference_5b19855f45265d0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9384BCD99A1C418A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9384bcd99a1c418a(regime);
                    bencher.iter(|| native_9384bcd99a1c418a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9384BCD99A1C418A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9384bcd99a1c418a(regime);
                    bencher.iter(|| rust_9384bcd99a1c418a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9384BCD99A1C418A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9384bcd99a1c418a(regime);
                    bencher.iter(|| reference_9384bcd99a1c418a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FDC70F50412EDC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fdc70f50412edc1(regime);
                    bencher.iter(|| native_3fdc70f50412edc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FDC70F50412EDC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fdc70f50412edc1(regime);
                    bencher.iter(|| rust_3fdc70f50412edc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FDC70F50412EDC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fdc70f50412edc1(regime);
                    bencher.iter(|| reference_3fdc70f50412edc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B49CAC0B505D6B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b49cac0b505d6b69(regime);
                    bencher.iter(|| rust_b49cac0b505d6b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B49CAC0B505D6B69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b49cac0b505d6b69(regime);
                    bencher.iter(|| reference_b49cac0b505d6b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74CEAEFB9F94AAC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74ceaefb9f94aac1(regime);
                    bencher.iter(|| native_74ceaefb9f94aac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74CEAEFB9F94AAC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74ceaefb9f94aac1(regime);
                    bencher.iter(|| rust_74ceaefb9f94aac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74CEAEFB9F94AAC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74ceaefb9f94aac1(regime);
                    bencher.iter(|| reference_74ceaefb9f94aac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC202BDB440B6CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc202bdb440b6cfb(regime);
                    bencher.iter(|| native_bc202bdb440b6cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC202BDB440B6CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc202bdb440b6cfb(regime);
                    bencher.iter(|| rust_bc202bdb440b6cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC202BDB440B6CFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc202bdb440b6cfb(regime);
                    bencher.iter(|| reference_bc202bdb440b6cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A4E9F0FEF3FA9F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a4e9f0fef3fa9f5(regime);
                    bencher.iter(|| native_2a4e9f0fef3fa9f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A4E9F0FEF3FA9F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a4e9f0fef3fa9f5(regime);
                    bencher.iter(|| rust_2a4e9f0fef3fa9f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A4E9F0FEF3FA9F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a4e9f0fef3fa9f5(regime);
                    bencher.iter(|| reference_2a4e9f0fef3fa9f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE3AAB4C507CC654.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de3aab4c507cc654(regime);
                    bencher.iter(|| native_de3aab4c507cc654(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE3AAB4C507CC654.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de3aab4c507cc654(regime);
                    bencher.iter(|| rust_de3aab4c507cc654(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE3AAB4C507CC654.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de3aab4c507cc654(regime);
                    bencher.iter(|| reference_de3aab4c507cc654(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4797AB813AC204B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4797ab813ac204b(regime);
                    bencher.iter(|| native_e4797ab813ac204b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4797AB813AC204B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4797ab813ac204b(regime);
                    bencher.iter(|| rust_e4797ab813ac204b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4797AB813AC204B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4797ab813ac204b(regime);
                    bencher.iter(|| reference_e4797ab813ac204b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE3484AC043A02B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee3484ac043a02b0(regime);
                    bencher.iter(|| native_ee3484ac043a02b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE3484AC043A02B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee3484ac043a02b0(regime);
                    bencher.iter(|| rust_ee3484ac043a02b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE3484AC043A02B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee3484ac043a02b0(regime);
                    bencher.iter(|| reference_ee3484ac043a02b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_462968ACF93E2347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_462968acf93e2347(regime);
                    bencher.iter(|| native_462968acf93e2347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_462968ACF93E2347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_462968acf93e2347(regime);
                    bencher.iter(|| rust_462968acf93e2347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_462968ACF93E2347.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_462968acf93e2347(regime);
                    bencher.iter(|| reference_462968acf93e2347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A624D63DFA6F0AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a624d63dfa6f0ac0(regime);
                    bencher.iter(|| native_a624d63dfa6f0ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A624D63DFA6F0AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a624d63dfa6f0ac0(regime);
                    bencher.iter(|| rust_a624d63dfa6f0ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A624D63DFA6F0AC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a624d63dfa6f0ac0(regime);
                    bencher.iter(|| reference_a624d63dfa6f0ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FCB82CAF2E31616.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fcb82caf2e31616(regime);
                    bencher.iter(|| native_3fcb82caf2e31616(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FCB82CAF2E31616.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fcb82caf2e31616(regime);
                    bencher.iter(|| rust_3fcb82caf2e31616(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FCB82CAF2E31616.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fcb82caf2e31616(regime);
                    bencher.iter(|| reference_3fcb82caf2e31616(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B2C4DAADFBCCCD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b2c4daadfbcccd4(regime);
                    bencher.iter(|| native_7b2c4daadfbcccd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B2C4DAADFBCCCD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b2c4daadfbcccd4(regime);
                    bencher.iter(|| rust_7b2c4daadfbcccd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B2C4DAADFBCCCD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b2c4daadfbcccd4(regime);
                    bencher.iter(|| reference_7b2c4daadfbcccd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDD000AAED3B08FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdd000aaed3b08fa(regime);
                    bencher.iter(|| native_cdd000aaed3b08fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDD000AAED3B08FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdd000aaed3b08fa(regime);
                    bencher.iter(|| rust_cdd000aaed3b08fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDD000AAED3B08FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdd000aaed3b08fa(regime);
                    bencher.iter(|| reference_cdd000aaed3b08fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_000786B1571540CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_000786b1571540ce(regime);
                    bencher.iter(|| native_000786b1571540ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_000786B1571540CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_000786b1571540ce(regime);
                    bencher.iter(|| rust_000786b1571540ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_000786B1571540CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_000786b1571540ce(regime);
                    bencher.iter(|| reference_000786b1571540ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0475DDF342D5E42F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0475ddf342d5e42f(regime);
                    bencher.iter(|| native_0475ddf342d5e42f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0475DDF342D5E42F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0475ddf342d5e42f(regime);
                    bencher.iter(|| rust_0475ddf342d5e42f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0475DDF342D5E42F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0475ddf342d5e42f(regime);
                    bencher.iter(|| reference_0475ddf342d5e42f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA1E4B7E3C7B1FD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea1e4b7e3c7b1fd8(regime);
                    bencher.iter(|| native_ea1e4b7e3c7b1fd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA1E4B7E3C7B1FD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea1e4b7e3c7b1fd8(regime);
                    bencher.iter(|| rust_ea1e4b7e3c7b1fd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA1E4B7E3C7B1FD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea1e4b7e3c7b1fd8(regime);
                    bencher.iter(|| reference_ea1e4b7e3c7b1fd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1A771A0F773ADDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1a771a0f773adda(regime);
                    bencher.iter(|| native_f1a771a0f773adda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1A771A0F773ADDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1a771a0f773adda(regime);
                    bencher.iter(|| rust_f1a771a0f773adda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1A771A0F773ADDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1a771a0f773adda(regime);
                    bencher.iter(|| reference_f1a771a0f773adda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBE549844CFDCF14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebe549844cfdcf14(regime);
                    bencher.iter(|| native_ebe549844cfdcf14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBE549844CFDCF14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebe549844cfdcf14(regime);
                    bencher.iter(|| rust_ebe549844cfdcf14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBE549844CFDCF14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebe549844cfdcf14(regime);
                    bencher.iter(|| reference_ebe549844cfdcf14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74CA67B9B8D602F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74ca67b9b8d602f6(regime);
                    bencher.iter(|| native_74ca67b9b8d602f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74CA67B9B8D602F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74ca67b9b8d602f6(regime);
                    bencher.iter(|| rust_74ca67b9b8d602f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74CA67B9B8D602F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74ca67b9b8d602f6(regime);
                    bencher.iter(|| reference_74ca67b9b8d602f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD16EC5CF8878B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad16ec5cf8878b46(regime);
                    bencher.iter(|| native_ad16ec5cf8878b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD16EC5CF8878B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad16ec5cf8878b46(regime);
                    bencher.iter(|| rust_ad16ec5cf8878b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD16EC5CF8878B46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad16ec5cf8878b46(regime);
                    bencher.iter(|| reference_ad16ec5cf8878b46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5858EF9A32561915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5858ef9a32561915(regime);
                    bencher.iter(|| native_5858ef9a32561915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5858EF9A32561915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5858ef9a32561915(regime);
                    bencher.iter(|| rust_5858ef9a32561915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5858EF9A32561915.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5858ef9a32561915(regime);
                    bencher.iter(|| reference_5858ef9a32561915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CB77C40E96CC2B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cb77c40e96cc2b7(regime);
                    bencher.iter(|| native_2cb77c40e96cc2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CB77C40E96CC2B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cb77c40e96cc2b7(regime);
                    bencher.iter(|| rust_2cb77c40e96cc2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CB77C40E96CC2B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cb77c40e96cc2b7(regime);
                    bencher.iter(|| reference_2cb77c40e96cc2b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_708E16D60716039D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_708e16d60716039d(regime);
                    bencher.iter(|| native_708e16d60716039d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_708E16D60716039D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_708e16d60716039d(regime);
                    bencher.iter(|| rust_708e16d60716039d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_708E16D60716039D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_708e16d60716039d(regime);
                    bencher.iter(|| reference_708e16d60716039d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF44DE639A8AC5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf44de639a8ac5c5(regime);
                    bencher.iter(|| native_bf44de639a8ac5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF44DE639A8AC5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf44de639a8ac5c5(regime);
                    bencher.iter(|| rust_bf44de639a8ac5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF44DE639A8AC5C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf44de639a8ac5c5(regime);
                    bencher.iter(|| reference_bf44de639a8ac5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F2BFB65C4CD3B917.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2bfb65c4cd3b917(regime);
                    bencher.iter(|| native_f2bfb65c4cd3b917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2BFB65C4CD3B917.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2bfb65c4cd3b917(regime);
                    bencher.iter(|| rust_f2bfb65c4cd3b917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2BFB65C4CD3B917.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2bfb65c4cd3b917(regime);
                    bencher.iter(|| reference_f2bfb65c4cd3b917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5E4F9150F13B34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5e4f9150f13b34c(regime);
                    bencher.iter(|| native_c5e4f9150f13b34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5E4F9150F13B34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5e4f9150f13b34c(regime);
                    bencher.iter(|| rust_c5e4f9150f13b34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5E4F9150F13B34C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5e4f9150f13b34c(regime);
                    bencher.iter(|| reference_c5e4f9150f13b34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F23DB767FBE1F09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f23db767fbe1f09(regime);
                    bencher.iter(|| native_7f23db767fbe1f09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F23DB767FBE1F09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f23db767fbe1f09(regime);
                    bencher.iter(|| rust_7f23db767fbe1f09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F23DB767FBE1F09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f23db767fbe1f09(regime);
                    bencher.iter(|| reference_7f23db767fbe1f09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41B2AD926EE49F39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41b2ad926ee49f39(regime);
                    bencher.iter(|| native_41b2ad926ee49f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41B2AD926EE49F39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41b2ad926ee49f39(regime);
                    bencher.iter(|| rust_41b2ad926ee49f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41B2AD926EE49F39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41b2ad926ee49f39(regime);
                    bencher.iter(|| reference_41b2ad926ee49f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2558BB82D03D726C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2558bb82d03d726c(regime);
                    bencher.iter(|| native_2558bb82d03d726c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2558BB82D03D726C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2558bb82d03d726c(regime);
                    bencher.iter(|| rust_2558bb82d03d726c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2558BB82D03D726C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2558bb82d03d726c(regime);
                    bencher.iter(|| reference_2558bb82d03d726c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CCFA31FB1478DB0D , RUST_CCFA31FB1478DB0D , REFERENCE_CCFA31FB1478DB0D , NATIVE_5B19855F45265D0C , RUST_5B19855F45265D0C , REFERENCE_5B19855F45265D0C , NATIVE_9384BCD99A1C418A , RUST_9384BCD99A1C418A , REFERENCE_9384BCD99A1C418A , NATIVE_3FDC70F50412EDC1 , RUST_3FDC70F50412EDC1 , REFERENCE_3FDC70F50412EDC1 , RUST_B49CAC0B505D6B69 , REFERENCE_B49CAC0B505D6B69 , NATIVE_74CEAEFB9F94AAC1 , RUST_74CEAEFB9F94AAC1 , REFERENCE_74CEAEFB9F94AAC1 , NATIVE_BC202BDB440B6CFB , RUST_BC202BDB440B6CFB , REFERENCE_BC202BDB440B6CFB , NATIVE_2A4E9F0FEF3FA9F5 , RUST_2A4E9F0FEF3FA9F5 , REFERENCE_2A4E9F0FEF3FA9F5 , NATIVE_DE3AAB4C507CC654 , RUST_DE3AAB4C507CC654 , REFERENCE_DE3AAB4C507CC654 , NATIVE_E4797AB813AC204B , RUST_E4797AB813AC204B , REFERENCE_E4797AB813AC204B , NATIVE_EE3484AC043A02B0 , RUST_EE3484AC043A02B0 , REFERENCE_EE3484AC043A02B0 , NATIVE_462968ACF93E2347 , RUST_462968ACF93E2347 , REFERENCE_462968ACF93E2347 , NATIVE_A624D63DFA6F0AC0 , RUST_A624D63DFA6F0AC0 , REFERENCE_A624D63DFA6F0AC0 , NATIVE_3FCB82CAF2E31616 , RUST_3FCB82CAF2E31616 , REFERENCE_3FCB82CAF2E31616 , NATIVE_7B2C4DAADFBCCCD4 , RUST_7B2C4DAADFBCCCD4 , REFERENCE_7B2C4DAADFBCCCD4 , NATIVE_CDD000AAED3B08FA , RUST_CDD000AAED3B08FA , REFERENCE_CDD000AAED3B08FA , NATIVE_000786B1571540CE , RUST_000786B1571540CE , REFERENCE_000786B1571540CE , NATIVE_0475DDF342D5E42F , RUST_0475DDF342D5E42F , REFERENCE_0475DDF342D5E42F , NATIVE_EA1E4B7E3C7B1FD8 , RUST_EA1E4B7E3C7B1FD8 , REFERENCE_EA1E4B7E3C7B1FD8 , NATIVE_F1A771A0F773ADDA , RUST_F1A771A0F773ADDA , REFERENCE_F1A771A0F773ADDA , NATIVE_EBE549844CFDCF14 , RUST_EBE549844CFDCF14 , REFERENCE_EBE549844CFDCF14 , NATIVE_74CA67B9B8D602F6 , RUST_74CA67B9B8D602F6 , REFERENCE_74CA67B9B8D602F6 , NATIVE_AD16EC5CF8878B46 , RUST_AD16EC5CF8878B46 , REFERENCE_AD16EC5CF8878B46 , NATIVE_5858EF9A32561915 , RUST_5858EF9A32561915 , REFERENCE_5858EF9A32561915 , NATIVE_2CB77C40E96CC2B7 , RUST_2CB77C40E96CC2B7 , REFERENCE_2CB77C40E96CC2B7 , NATIVE_708E16D60716039D , RUST_708E16D60716039D , REFERENCE_708E16D60716039D , NATIVE_BF44DE639A8AC5C5 , RUST_BF44DE639A8AC5C5 , REFERENCE_BF44DE639A8AC5C5 , NATIVE_F2BFB65C4CD3B917 , RUST_F2BFB65C4CD3B917 , REFERENCE_F2BFB65C4CD3B917 , NATIVE_C5E4F9150F13B34C , RUST_C5E4F9150F13B34C , REFERENCE_C5E4F9150F13B34C , NATIVE_7F23DB767FBE1F09 , RUST_7F23DB767FBE1F09 , REFERENCE_7F23DB767FBE1F09 , NATIVE_41B2AD926EE49F39 , RUST_41B2AD926EE49F39 , REFERENCE_41B2AD926EE49F39 , NATIVE_2558BB82D03D726C , RUST_2558BB82D03D726C , REFERENCE_2558BB82D03D726C] , } , } ,);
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
