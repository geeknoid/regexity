//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_anchored_004";
regexity::regex!(
    Native0,
    "(?:^|\\s)--experimental-package-map=(?:\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|\\S+)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:^|\\s)--experimental-package-map=(?:\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|\\S+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?:^|\\s)nocode(?:\\s|$)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?:^|\\s)nocode(?:\\s|$)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?:^|\\n)(.* doesn't exist)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?:^|\\n)(.* doesn't exist)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(?:^|&)([^&=]*)=?([^&]*)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(?:^|&)([^&=]*)=?([^&]*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?:^|;)\\s*display\\s*:", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?:^|;)\\s*display\\s*:", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?:^|\\/|\\\\)node_modules[\\\\/](@[^/\\\\]+[\\\\/][^\\\\/]+|[^\\\\/]+)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?:^|\\/|\\\\)node_modules[\\\\/](@[^/\\\\]+[\\\\/][^\\\\/]+|[^\\\\/]+)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(^[.-]|[^a-z0-9_-])+", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(^[.-]|[^a-z0-9_-])+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(\\(eval at [^()]*)|(\\),.*$)",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\(eval at [^()]*)|(\\),.*$)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(^|@)\\S+:\\d+|.+line\\s+\\d+\\s+>\\s+(eval|Function).+",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(^|@)\\S+:\\d+|.+line\\s+\\d+\\s+>\\s+(eval|Function).+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^$|^\\d|[^\\$\\w\\xA0-\\uFFFF]",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^$|^\\d|[^\\$\\w\\xA0-\\uFFFF]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[\\s\\uFEFF\\xA0]+|[\\s\\uFEFF\\xA0]+$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[\\s\\uFEFF\\xA0]+|[\\s\\uFEFF\\xA0]+$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[^a-z0-9]+|[^a-z0-9]+$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[^a-z0-9]+|[^a-z0-9]+$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\s+|\\s+$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\s+|\\s+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^.*!|\\?[^?!]*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^.*!|\\?[^?!]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\s|\\s$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\s|\\s$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^\\?|&?(?:build|other)=[^&]*&?",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\?|&?(?:build|other)=[^&]*&?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^function\\s?\\(\\)\\s?\\{\\r?\\n?|\\r?\\n?\\}$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^function\\s?\\(\\)\\s?\\{\\r?\\n?|\\r?\\n?\\}$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\.+\\/|(?:\\/index)?\\.[a-zA-Z0-9]{1,4}(?:$|\\s|\\?)|\\s*\\+\\s*\\d+\\s*modules",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\.+\\/|(?:\\/index)?\\.[a-zA-Z0-9]{1,4}(?:$|\\s|\\?)|\\s*\\+\\s*\\d+\\s*modules",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\(#(\\d+)\\)|\\s#(\\d+)$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\(#(\\d+)\\)|\\s#(\\d+)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\/\\/[@#]\\s*sourceMappingURL=([^\\s'\"]+)\\s*$|\\/\\*[@#]\\s*sourceMappingURL=[^\\s*'\"]+\\s*\\*\\/\\s*$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\/\\/[@#]\\s*sourceMappingURL=([^\\s'\"]+)\\s*$|\\/\\*[@#]\\s*sourceMappingURL=[^\\s*'\"]+\\s*\\*\\/\\s*$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\s+|\\/\\*[\\s\\S]*?\\*\\/|\\/\\/[^\\n]*(?:\\n|$)|import\\s*(?:\"(?:[^\"\\\\\\n]|\\\\.)*\"|'(?:[^'\\\\\\n]|\\\\.)*')\\s*;*",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\s+|\\/\\*[\\s\\S]*?\\*\\/|\\/\\/[^\\n]*(?:\\n|$)|import\\s*(?:\"(?:[^\"\\\\\\n]|\\\\.)*\"|'(?:[^'\\\\\\n]|\\\\.)*')\\s*;*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 1070usize,
        id: "58244ca61626ad4e",
        pattern: "(?:^|\\s)--experimental-package-map=(?:\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/exec/lifecycle/src/index.ts",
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
        index: 1076usize,
        id: "f165b76623da14b5",
        pattern: "(?:^|\\s)nocode(?:\\s|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 1064usize,
        id: "a38890cc5bbca6f9",
        pattern: "(?:^|\\n)(.* doesn't exist)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 1034usize,
        id: "7733249d661eefc4",
        pattern: "(?:^|&)([^&=]*)=?([^&]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/engine.io-client/lib/contrib/parseuri.ts",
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
        index: 1043usize,
        id: "bd95b7475056dc20",
        pattern: "(?:^|;)\\s*display\\s*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/modules/style.ts",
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
        index: 1060usize,
        id: "29730932ae66b33f",
        pattern: "(?:^|\\/|\\\\)node_modules[\\\\/](@[^/\\\\]+[\\\\/][^\\\\/]+|[^\\\\/]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/node.js",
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
        index: 2896usize,
        id: "368e4617766c543e",
        pattern: "(^[.-]|[^a-z0-9_-])+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ids/IdHelpers.js",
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
        index: 2598usize,
        id: "0f17b2f503c290ec",
        pattern: "(\\(eval at [^()]*)|(\\),.*$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 2941usize,
        id: "0b9f44b2be545107",
        pattern: "(^|@)\\S+:\\d+|.+line\\s+\\d+\\s+>\\s+(eval|Function).+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 8701usize,
        id: "f06c93cce51bf695",
        pattern: "^$|^\\d|[^\\$\\w\\xA0-\\uFFFF]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
        index: 11271usize,
        id: "98a6c69b1f22b579",
        pattern: "^[\\s\\uFEFF\\xA0]+|[\\s\\uFEFF\\xA0]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/utils.js",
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
        index: 11400usize,
        id: "a788ff18683c89a7",
        pattern: "^[^a-z0-9]+|[^a-z0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/schemes/HttpUriPlugin.js",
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
        index: 12283usize,
        id: "bb49b3911bbb648d",
        pattern: "^\\s+|\\s+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-styles.ts",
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
        index: 10374usize,
        id: "d6a3ca6030eefd85",
        pattern: "^.*!|\\?[^?!]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/optimize/SplitChunksPlugin.js",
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
        index: 12289usize,
        id: "0981aa29bb4003b3",
        pattern: "^\\s|\\s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 11865usize,
        id: "bd71bf40af535fe1",
        pattern: "^\\?|&?(?:build|other)=[^&]*&?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/asset/perf-ui.js",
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
        index: 12526usize,
        id: "def79018319aaa90",
        pattern: "^function\\s?\\(\\)\\s?\\{\\r?\\n?|\\r?\\n?\\}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
        index: 6664usize,
        id: "52f128fdc716a45e",
        pattern: "\\.+\\/|(?:\\/index)?\\.[a-zA-Z0-9]{1,4}(?:$|\\s|\\?)|\\s*\\+\\s*\\d+\\s*modules",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/concatenate.js",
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
        index: 6368usize,
        id: "9575b6342a37bc23",
        pattern: "\\(#(\\d+)\\)|\\s#(\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 6874usize,
        id: "ea89d0fa8aaf42a3",
        pattern: "\\/\\/[@#]\\s*sourceMappingURL=([^\\s'\"]+)\\s*$|\\/\\*[@#]\\s*sourceMappingURL=[^\\s*'\"]+\\s*\\*\\/\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/module-runner/sourcemap/interceptor.ts",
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
        index: 8334usize,
        id: "ac27d49ef36fac95",
        pattern: "\\s+|\\/\\*[\\s\\S]*?\\*\\/|\\/\\/[^\\n]*(?:\\n|$)|import\\s*(?:\"(?:[^\"\\\\\\n]|\\\\.)*\"|'(?:[^'\\\\\\n]|\\\\.)*')\\s*;*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
];
mod measurements {
    use super::*;
    fn setup_native_58244ca61626ad4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58244CA61626AD4E,
        GROUP_NAME,
        "count_javascript_s_experimental_package_map_58244ca61626ad4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58244ca61626ad4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58244ca61626ad4e)]
    fn native_58244ca61626ad4e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58244ca61626ad4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58244ca61626ad4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58244CA61626AD4E,
        GROUP_NAME,
        "count_rust_s_experimental_package_map_58244ca61626ad4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58244ca61626ad4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58244ca61626ad4e)]
    fn rust_58244ca61626ad4e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58244ca61626ad4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58244ca61626ad4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58244CA61626AD4E,
        GROUP_NAME,
        "count_rust_s_experimental_package_map_58244ca61626ad4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58244ca61626ad4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58244ca61626ad4e)]
    fn reference_58244ca61626ad4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58244ca61626ad4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f165b76623da14b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F165B76623DA14B5,
        GROUP_NAME,
        "count_javascript_s_nocode_s_f165b76623da14b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f165b76623da14b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f165b76623da14b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f165b76623da14b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f165b76623da14b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f165b76623da14b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f165b76623da14b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f165b76623da14b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f165b76623da14b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f165b76623da14b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f165b76623da14b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f165b76623da14b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f165b76623da14b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f165b76623da14b5)]
    fn native_f165b76623da14b5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f165b76623da14b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f165b76623da14b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F165B76623DA14B5,
        GROUP_NAME,
        "count_rust_s_nocode_s_f165b76623da14b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f165b76623da14b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f165b76623da14b5)]
    fn rust_f165b76623da14b5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f165b76623da14b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f165b76623da14b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F165B76623DA14B5,
        GROUP_NAME,
        "count_rust_s_nocode_s_f165b76623da14b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f165b76623da14b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f165b76623da14b5)]
    fn reference_f165b76623da14b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f165b76623da14b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a38890cc5bbca6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A38890CC5BBCA6F9,
        GROUP_NAME,
        "count_javascript_n_doesn_t_exist_a38890cc5bbca6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a38890cc5bbca6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a38890cc5bbca6f9)]
    fn native_a38890cc5bbca6f9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a38890cc5bbca6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a38890cc5bbca6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A38890CC5BBCA6F9,
        GROUP_NAME,
        "count_rust_n_doesn_t_exist_a38890cc5bbca6f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a38890cc5bbca6f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a38890cc5bbca6f9)]
    fn rust_a38890cc5bbca6f9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a38890cc5bbca6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a38890cc5bbca6f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A38890CC5BBCA6F9,
        GROUP_NAME,
        "count_rust_n_doesn_t_exist_a38890cc5bbca6f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a38890cc5bbca6f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a38890cc5bbca6f9)]
    fn reference_a38890cc5bbca6f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a38890cc5bbca6f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7733249d661eefc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7733249D661EEFC4,
        GROUP_NAME,
        "count_rust_pattern_7733249d661eefc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7733249d661eefc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7733249d661eefc4)]
    fn rust_7733249d661eefc4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7733249d661eefc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7733249d661eefc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7733249D661EEFC4,
        GROUP_NAME,
        "count_rust_pattern_7733249d661eefc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7733249d661eefc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7733249d661eefc4)]
    fn reference_7733249d661eefc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7733249d661eefc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd95b7475056dc20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD95B7475056DC20,
        GROUP_NAME,
        "count_javascript_s_display_s_bd95b7475056dc20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd95b7475056dc20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd95b7475056dc20)]
    fn native_bd95b7475056dc20(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd95b7475056dc20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd95b7475056dc20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD95B7475056DC20,
        GROUP_NAME,
        "count_rust_s_display_s_bd95b7475056dc20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd95b7475056dc20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd95b7475056dc20)]
    fn rust_bd95b7475056dc20(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd95b7475056dc20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd95b7475056dc20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD95B7475056DC20,
        GROUP_NAME,
        "count_rust_s_display_s_bd95b7475056dc20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd95b7475056dc20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd95b7475056dc20)]
    fn reference_bd95b7475056dc20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd95b7475056dc20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29730932ae66b33f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29730932AE66B33F,
        GROUP_NAME,
        "count_rust_node_modules_29730932ae66b33f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29730932ae66b33f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29730932ae66b33f)]
    fn rust_29730932ae66b33f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29730932ae66b33f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29730932ae66b33f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29730932AE66B33F,
        GROUP_NAME,
        "count_rust_node_modules_29730932ae66b33f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29730932ae66b33f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29730932ae66b33f)]
    fn reference_29730932ae66b33f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29730932ae66b33f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_368e4617766c543e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_368E4617766C543E,
        GROUP_NAME,
        "count_rust_a_z0_9_368e4617766c543e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_368e4617766c543e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_368e4617766c543e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_368e4617766c543e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_368e4617766c543e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_368e4617766c543e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_368e4617766c543e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_368e4617766c543e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_368e4617766c543e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_368e4617766c543e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_368e4617766c543e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_368e4617766c543e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_368e4617766c543e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_368e4617766c543e)]
    fn rust_368e4617766c543e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_368e4617766c543e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_368e4617766c543e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_368E4617766C543E,
        GROUP_NAME,
        "count_rust_a_z0_9_368e4617766c543e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_368e4617766c543e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_368e4617766c543e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_368e4617766c543e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_368e4617766c543e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_368e4617766c543e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_368e4617766c543e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_368e4617766c543e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_368e4617766c543e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_368e4617766c543e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_368e4617766c543e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_368e4617766c543e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_368e4617766c543e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_368e4617766c543e)]
    fn reference_368e4617766c543e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_368e4617766c543e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f17b2f503c290ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F17B2F503C290EC,
        GROUP_NAME,
        "count_javascript_eval_at_0f17b2f503c290ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f17b2f503c290ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f17b2f503c290ec)]
    fn native_0f17b2f503c290ec(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f17b2f503c290ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f17b2f503c290ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F17B2F503C290EC,
        GROUP_NAME,
        "count_rust_eval_at_0f17b2f503c290ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f17b2f503c290ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f17b2f503c290ec)]
    fn rust_0f17b2f503c290ec(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f17b2f503c290ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f17b2f503c290ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F17B2F503C290EC,
        GROUP_NAME,
        "count_rust_eval_at_0f17b2f503c290ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f17b2f503c290ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f17b2f503c290ec)]
    fn reference_0f17b2f503c290ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f17b2f503c290ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b9f44b2be545107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B9F44B2BE545107,
        GROUP_NAME,
        "count_javascript_s_d_line_s_0b9f44b2be545107"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b9f44b2be545107)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b9f44b2be545107)]
    fn native_0b9f44b2be545107(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b9f44b2be545107"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b9f44b2be545107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B9F44B2BE545107,
        GROUP_NAME,
        "count_rust_s_d_line_s_0b9f44b2be545107"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b9f44b2be545107)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b9f44b2be545107)]
    fn rust_0b9f44b2be545107(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b9f44b2be545107"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b9f44b2be545107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B9F44B2BE545107,
        GROUP_NAME,
        "count_rust_s_d_line_s_0b9f44b2be545107"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b9f44b2be545107)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b9f44b2be545107)]
    fn reference_0b9f44b2be545107(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b9f44b2be545107"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f06c93cce51bf695(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F06C93CCE51BF695,
        GROUP_NAME,
        "count_javascript_d_w_xa0_uffff_f06c93cce51bf695"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::space_run(args = (8usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::alternating(args = (10usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f06c93cce51bf695)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f06c93cce51bf695)]
    fn native_f06c93cce51bf695(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f06c93cce51bf695"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f06c93cce51bf695(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F06C93CCE51BF695,
        GROUP_NAME,
        "count_rust_d_w_xa0_uffff_f06c93cce51bf695"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f06c93cce51bf695)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f06c93cce51bf695)]
    fn rust_f06c93cce51bf695(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f06c93cce51bf695"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f06c93cce51bf695(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F06C93CCE51BF695,
        GROUP_NAME,
        "count_rust_d_w_xa0_uffff_f06c93cce51bf695"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f06c93cce51bf695)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f06c93cce51bf695)]
    fn reference_f06c93cce51bf695(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f06c93cce51bf695"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98a6c69b1f22b579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98A6C69B1F22B579,
        GROUP_NAME,
        "count_javascript_s_ufeff_xa0_s_98a6c69b1f22b579"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::space_run(args = (8usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::alternating(args = (10usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98a6c69b1f22b579)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98a6c69b1f22b579)]
    fn native_98a6c69b1f22b579(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98a6c69b1f22b579"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a6c69b1f22b579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A6C69B1F22B579,
        GROUP_NAME,
        "count_rust_s_ufeff_xa0_s_98a6c69b1f22b579"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a6c69b1f22b579)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a6c69b1f22b579)]
    fn rust_98a6c69b1f22b579(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a6c69b1f22b579"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a6c69b1f22b579(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A6C69B1F22B579,
        GROUP_NAME,
        "count_rust_s_ufeff_xa0_s_98a6c69b1f22b579"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a6c69b1f22b579)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a6c69b1f22b579)]
    fn reference_98a6c69b1f22b579(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a6c69b1f22b579"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a788ff18683c89a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A788FF18683C89A7,
        GROUP_NAME,
        "count_rust_a_z0_9_a_a788ff18683c89a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a788ff18683c89a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a788ff18683c89a7)]
    fn rust_a788ff18683c89a7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a788ff18683c89a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a788ff18683c89a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A788FF18683C89A7,
        GROUP_NAME,
        "count_rust_a_z0_9_a_a788ff18683c89a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a788ff18683c89a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a788ff18683c89a7)]
    fn reference_a788ff18683c89a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a788ff18683c89a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb49b3911bbb648d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB49B3911BBB648D,
        GROUP_NAME,
        "count_javascript_s_s_bb49b3911bbb648d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb49b3911bbb648d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb49b3911bbb648d)]
    fn native_bb49b3911bbb648d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb49b3911bbb648d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb49b3911bbb648d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB49B3911BBB648D, GROUP_NAME, "count_rust_s_s_bb49b3911bbb648d")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb49b3911bbb648d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb49b3911bbb648d)]
    fn rust_bb49b3911bbb648d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb49b3911bbb648d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb49b3911bbb648d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB49B3911BBB648D,
        GROUP_NAME,
        "count_rust_s_s_bb49b3911bbb648d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb49b3911bbb648d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb49b3911bbb648d)]
    fn reference_bb49b3911bbb648d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb49b3911bbb648d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6a3ca6030eefd85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6A3CA6030EEFD85,
        GROUP_NAME,
        "count_javascript_pattern_d6a3ca6030eefd85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6a3ca6030eefd85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6a3ca6030eefd85)]
    fn native_d6a3ca6030eefd85(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6a3ca6030eefd85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6a3ca6030eefd85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6A3CA6030EEFD85,
        GROUP_NAME,
        "count_rust_pattern_d6a3ca6030eefd85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6a3ca6030eefd85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6a3ca6030eefd85)]
    fn rust_d6a3ca6030eefd85(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6a3ca6030eefd85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6a3ca6030eefd85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6A3CA6030EEFD85,
        GROUP_NAME,
        "count_rust_pattern_d6a3ca6030eefd85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6a3ca6030eefd85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6a3ca6030eefd85)]
    fn reference_d6a3ca6030eefd85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6a3ca6030eefd85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0981aa29bb4003b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0981AA29BB4003B3,
        GROUP_NAME,
        "count_javascript_s_s_0981aa29bb4003b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0981aa29bb4003b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0981aa29bb4003b3)]
    fn native_0981aa29bb4003b3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0981aa29bb4003b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0981aa29bb4003b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0981AA29BB4003B3, GROUP_NAME, "count_rust_s_s_0981aa29bb4003b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0981aa29bb4003b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0981aa29bb4003b3)]
    fn rust_0981aa29bb4003b3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0981aa29bb4003b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0981aa29bb4003b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0981AA29BB4003B3,
        GROUP_NAME,
        "count_rust_s_s_0981aa29bb4003b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0981aa29bb4003b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0981aa29bb4003b3)]
    fn reference_0981aa29bb4003b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0981aa29bb4003b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd71bf40af535fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD71BF40AF535FE1,
        GROUP_NAME,
        "count_rust_build_other_bd71bf40af535fe1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd71bf40af535fe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd71bf40af535fe1)]
    fn rust_bd71bf40af535fe1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd71bf40af535fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd71bf40af535fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD71BF40AF535FE1,
        GROUP_NAME,
        "count_rust_build_other_bd71bf40af535fe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd71bf40af535fe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd71bf40af535fe1)]
    fn reference_bd71bf40af535fe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd71bf40af535fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_def79018319aaa90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEF79018319AAA90,
        GROUP_NAME,
        "count_javascript_function_s_s_r_def79018319aaa90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_def79018319aaa90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_def79018319aaa90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_def79018319aaa90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_def79018319aaa90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_def79018319aaa90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_def79018319aaa90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_def79018319aaa90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_def79018319aaa90)]
    #[bench::space_run(args = (8usize), setup = setup_native_def79018319aaa90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_def79018319aaa90)]
    #[bench::alternating(args = (10usize), setup = setup_native_def79018319aaa90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_def79018319aaa90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_def79018319aaa90)]
    fn native_def79018319aaa90(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_def79018319aaa90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_def79018319aaa90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEF79018319AAA90,
        GROUP_NAME,
        "count_rust_function_s_s_r_def79018319aaa90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_def79018319aaa90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_def79018319aaa90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_def79018319aaa90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_def79018319aaa90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_def79018319aaa90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_def79018319aaa90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_def79018319aaa90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_def79018319aaa90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_def79018319aaa90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_def79018319aaa90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_def79018319aaa90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_def79018319aaa90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_def79018319aaa90)]
    fn rust_def79018319aaa90(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_def79018319aaa90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_def79018319aaa90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEF79018319AAA90,
        GROUP_NAME,
        "count_rust_function_s_s_r_def79018319aaa90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_def79018319aaa90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_def79018319aaa90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_def79018319aaa90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_def79018319aaa90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_def79018319aaa90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_def79018319aaa90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_def79018319aaa90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_def79018319aaa90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_def79018319aaa90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_def79018319aaa90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_def79018319aaa90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_def79018319aaa90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_def79018319aaa90)]
    fn reference_def79018319aaa90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_def79018319aaa90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52f128fdc716a45e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52F128FDC716A45E,
        GROUP_NAME,
        "count_javascript_index_a_za_z0_52f128fdc716a45e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::space_run(args = (8usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::alternating(args = (10usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52f128fdc716a45e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52f128fdc716a45e)]
    fn native_52f128fdc716a45e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52f128fdc716a45e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52f128fdc716a45e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52F128FDC716A45E,
        GROUP_NAME,
        "count_rust_index_a_za_z0_52f128fdc716a45e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52f128fdc716a45e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52f128fdc716a45e)]
    fn rust_52f128fdc716a45e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52f128fdc716a45e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52f128fdc716a45e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52F128FDC716A45E,
        GROUP_NAME,
        "count_rust_index_a_za_z0_52f128fdc716a45e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52f128fdc716a45e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52f128fdc716a45e)]
    fn reference_52f128fdc716a45e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52f128fdc716a45e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9575b6342a37bc23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9575B6342A37BC23,
        GROUP_NAME,
        "count_javascript_d_s_d_9575b6342a37bc23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::space_run(args = (8usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::alternating(args = (10usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9575b6342a37bc23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9575b6342a37bc23)]
    fn native_9575b6342a37bc23(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9575b6342a37bc23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9575b6342a37bc23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9575B6342A37BC23, GROUP_NAME, "count_rust_d_s_d_9575b6342a37bc23")]
    #[bench::empty(args = (0usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9575b6342a37bc23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9575b6342a37bc23)]
    fn rust_9575b6342a37bc23(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9575b6342a37bc23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9575b6342a37bc23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9575B6342A37BC23,
        GROUP_NAME,
        "count_rust_d_s_d_9575b6342a37bc23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9575b6342a37bc23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9575b6342a37bc23)]
    fn reference_9575b6342a37bc23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9575b6342a37bc23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea89d0fa8aaf42a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA89D0FA8AAF42A3,
        GROUP_NAME,
        "count_javascript_s_sourcemappingurl_s_s_ea89d0fa8aaf42a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea89d0fa8aaf42a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea89d0fa8aaf42a3)]
    fn native_ea89d0fa8aaf42a3(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea89d0fa8aaf42a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea89d0fa8aaf42a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA89D0FA8AAF42A3,
        GROUP_NAME,
        "count_rust_s_sourcemappingurl_s_s_ea89d0fa8aaf42a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea89d0fa8aaf42a3)]
    fn rust_ea89d0fa8aaf42a3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea89d0fa8aaf42a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea89d0fa8aaf42a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA89D0FA8AAF42A3,
        GROUP_NAME,
        "count_rust_s_sourcemappingurl_s_s_ea89d0fa8aaf42a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea89d0fa8aaf42a3)]
    fn reference_ea89d0fa8aaf42a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea89d0fa8aaf42a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac27d49ef36fac95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC27D49EF36FAC95,
        GROUP_NAME,
        "count_javascript_s_s_s_n_ac27d49ef36fac95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac27d49ef36fac95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac27d49ef36fac95)]
    fn native_ac27d49ef36fac95(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac27d49ef36fac95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac27d49ef36fac95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC27D49EF36FAC95,
        GROUP_NAME,
        "count_rust_s_s_s_n_ac27d49ef36fac95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac27d49ef36fac95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac27d49ef36fac95)]
    fn rust_ac27d49ef36fac95(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac27d49ef36fac95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac27d49ef36fac95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC27D49EF36FAC95,
        GROUP_NAME,
        "count_rust_s_s_s_n_ac27d49ef36fac95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac27d49ef36fac95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac27d49ef36fac95)]
    fn reference_ac27d49ef36fac95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac27d49ef36fac95"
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
                criterion::BenchmarkId::new(NATIVE_58244CA61626AD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58244ca61626ad4e(regime);
                    bencher.iter(|| native_58244ca61626ad4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58244CA61626AD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58244ca61626ad4e(regime);
                    bencher.iter(|| rust_58244ca61626ad4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58244CA61626AD4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58244ca61626ad4e(regime);
                    bencher.iter(|| reference_58244ca61626ad4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F165B76623DA14B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f165b76623da14b5(regime);
                    bencher.iter(|| native_f165b76623da14b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F165B76623DA14B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f165b76623da14b5(regime);
                    bencher.iter(|| rust_f165b76623da14b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F165B76623DA14B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f165b76623da14b5(regime);
                    bencher.iter(|| reference_f165b76623da14b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A38890CC5BBCA6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a38890cc5bbca6f9(regime);
                    bencher.iter(|| native_a38890cc5bbca6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A38890CC5BBCA6F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a38890cc5bbca6f9(regime);
                    bencher.iter(|| rust_a38890cc5bbca6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A38890CC5BBCA6F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a38890cc5bbca6f9(regime);
                    bencher.iter(|| reference_a38890cc5bbca6f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7733249D661EEFC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7733249d661eefc4(regime);
                    bencher.iter(|| rust_7733249d661eefc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7733249D661EEFC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7733249d661eefc4(regime);
                    bencher.iter(|| reference_7733249d661eefc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD95B7475056DC20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd95b7475056dc20(regime);
                    bencher.iter(|| native_bd95b7475056dc20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD95B7475056DC20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd95b7475056dc20(regime);
                    bencher.iter(|| rust_bd95b7475056dc20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD95B7475056DC20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd95b7475056dc20(regime);
                    bencher.iter(|| reference_bd95b7475056dc20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29730932AE66B33F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29730932ae66b33f(regime);
                    bencher.iter(|| rust_29730932ae66b33f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29730932AE66B33F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29730932ae66b33f(regime);
                    bencher.iter(|| reference_29730932ae66b33f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_368E4617766C543E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_368e4617766c543e(regime);
                    bencher.iter(|| rust_368e4617766c543e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_368E4617766C543E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_368e4617766c543e(regime);
                    bencher.iter(|| reference_368e4617766c543e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F17B2F503C290EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f17b2f503c290ec(regime);
                    bencher.iter(|| native_0f17b2f503c290ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F17B2F503C290EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f17b2f503c290ec(regime);
                    bencher.iter(|| rust_0f17b2f503c290ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F17B2F503C290EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f17b2f503c290ec(regime);
                    bencher.iter(|| reference_0f17b2f503c290ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B9F44B2BE545107.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b9f44b2be545107(regime);
                    bencher.iter(|| native_0b9f44b2be545107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B9F44B2BE545107.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b9f44b2be545107(regime);
                    bencher.iter(|| rust_0b9f44b2be545107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B9F44B2BE545107.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b9f44b2be545107(regime);
                    bencher.iter(|| reference_0b9f44b2be545107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F06C93CCE51BF695.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f06c93cce51bf695(regime);
                    bencher.iter(|| native_f06c93cce51bf695(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F06C93CCE51BF695.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f06c93cce51bf695(regime);
                    bencher.iter(|| rust_f06c93cce51bf695(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F06C93CCE51BF695.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f06c93cce51bf695(regime);
                    bencher.iter(|| reference_f06c93cce51bf695(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98A6C69B1F22B579.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98a6c69b1f22b579(regime);
                    bencher.iter(|| native_98a6c69b1f22b579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A6C69B1F22B579.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a6c69b1f22b579(regime);
                    bencher.iter(|| rust_98a6c69b1f22b579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A6C69B1F22B579.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a6c69b1f22b579(regime);
                    bencher.iter(|| reference_98a6c69b1f22b579(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A788FF18683C89A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a788ff18683c89a7(regime);
                    bencher.iter(|| rust_a788ff18683c89a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A788FF18683C89A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a788ff18683c89a7(regime);
                    bencher.iter(|| reference_a788ff18683c89a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB49B3911BBB648D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb49b3911bbb648d(regime);
                    bencher.iter(|| native_bb49b3911bbb648d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB49B3911BBB648D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb49b3911bbb648d(regime);
                    bencher.iter(|| rust_bb49b3911bbb648d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB49B3911BBB648D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb49b3911bbb648d(regime);
                    bencher.iter(|| reference_bb49b3911bbb648d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6A3CA6030EEFD85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6a3ca6030eefd85(regime);
                    bencher.iter(|| native_d6a3ca6030eefd85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6A3CA6030EEFD85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6a3ca6030eefd85(regime);
                    bencher.iter(|| rust_d6a3ca6030eefd85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6A3CA6030EEFD85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6a3ca6030eefd85(regime);
                    bencher.iter(|| reference_d6a3ca6030eefd85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0981AA29BB4003B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0981aa29bb4003b3(regime);
                    bencher.iter(|| native_0981aa29bb4003b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0981AA29BB4003B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0981aa29bb4003b3(regime);
                    bencher.iter(|| rust_0981aa29bb4003b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0981AA29BB4003B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0981aa29bb4003b3(regime);
                    bencher.iter(|| reference_0981aa29bb4003b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD71BF40AF535FE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd71bf40af535fe1(regime);
                    bencher.iter(|| rust_bd71bf40af535fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD71BF40AF535FE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd71bf40af535fe1(regime);
                    bencher.iter(|| reference_bd71bf40af535fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEF79018319AAA90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_def79018319aaa90(regime);
                    bencher.iter(|| native_def79018319aaa90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEF79018319AAA90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_def79018319aaa90(regime);
                    bencher.iter(|| rust_def79018319aaa90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEF79018319AAA90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_def79018319aaa90(regime);
                    bencher.iter(|| reference_def79018319aaa90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52F128FDC716A45E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52f128fdc716a45e(regime);
                    bencher.iter(|| native_52f128fdc716a45e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52F128FDC716A45E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52f128fdc716a45e(regime);
                    bencher.iter(|| rust_52f128fdc716a45e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52F128FDC716A45E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52f128fdc716a45e(regime);
                    bencher.iter(|| reference_52f128fdc716a45e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9575B6342A37BC23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9575b6342a37bc23(regime);
                    bencher.iter(|| native_9575b6342a37bc23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9575B6342A37BC23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9575b6342a37bc23(regime);
                    bencher.iter(|| rust_9575b6342a37bc23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9575B6342A37BC23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9575b6342a37bc23(regime);
                    bencher.iter(|| reference_9575b6342a37bc23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA89D0FA8AAF42A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea89d0fa8aaf42a3(regime);
                    bencher.iter(|| native_ea89d0fa8aaf42a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA89D0FA8AAF42A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea89d0fa8aaf42a3(regime);
                    bencher.iter(|| rust_ea89d0fa8aaf42a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA89D0FA8AAF42A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea89d0fa8aaf42a3(regime);
                    bencher.iter(|| reference_ea89d0fa8aaf42a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC27D49EF36FAC95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac27d49ef36fac95(regime);
                    bencher.iter(|| native_ac27d49ef36fac95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC27D49EF36FAC95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac27d49ef36fac95(regime);
                    bencher.iter(|| rust_ac27d49ef36fac95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC27D49EF36FAC95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac27d49ef36fac95(regime);
                    bencher.iter(|| reference_ac27d49ef36fac95(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_58244CA61626AD4E , RUST_58244CA61626AD4E , REFERENCE_58244CA61626AD4E , NATIVE_F165B76623DA14B5 , RUST_F165B76623DA14B5 , REFERENCE_F165B76623DA14B5 , NATIVE_A38890CC5BBCA6F9 , RUST_A38890CC5BBCA6F9 , REFERENCE_A38890CC5BBCA6F9 , RUST_7733249D661EEFC4 , REFERENCE_7733249D661EEFC4 , NATIVE_BD95B7475056DC20 , RUST_BD95B7475056DC20 , REFERENCE_BD95B7475056DC20 , RUST_29730932AE66B33F , REFERENCE_29730932AE66B33F , RUST_368E4617766C543E , REFERENCE_368E4617766C543E , NATIVE_0F17B2F503C290EC , RUST_0F17B2F503C290EC , REFERENCE_0F17B2F503C290EC , NATIVE_0B9F44B2BE545107 , RUST_0B9F44B2BE545107 , REFERENCE_0B9F44B2BE545107 , NATIVE_F06C93CCE51BF695 , RUST_F06C93CCE51BF695 , REFERENCE_F06C93CCE51BF695 , NATIVE_98A6C69B1F22B579 , RUST_98A6C69B1F22B579 , REFERENCE_98A6C69B1F22B579 , RUST_A788FF18683C89A7 , REFERENCE_A788FF18683C89A7 , NATIVE_BB49B3911BBB648D , RUST_BB49B3911BBB648D , REFERENCE_BB49B3911BBB648D , NATIVE_D6A3CA6030EEFD85 , RUST_D6A3CA6030EEFD85 , REFERENCE_D6A3CA6030EEFD85 , NATIVE_0981AA29BB4003B3 , RUST_0981AA29BB4003B3 , REFERENCE_0981AA29BB4003B3 , RUST_BD71BF40AF535FE1 , REFERENCE_BD71BF40AF535FE1 , NATIVE_DEF79018319AAA90 , RUST_DEF79018319AAA90 , REFERENCE_DEF79018319AAA90 , NATIVE_52F128FDC716A45E , RUST_52F128FDC716A45E , REFERENCE_52F128FDC716A45E , NATIVE_9575B6342A37BC23 , RUST_9575B6342A37BC23 , REFERENCE_9575B6342A37BC23 , NATIVE_EA89D0FA8AAF42A3 , RUST_EA89D0FA8AAF42A3 , REFERENCE_EA89D0FA8AAF42A3 , NATIVE_AC27D49EF36FAC95 , RUST_AC27D49EF36FAC95 , REFERENCE_AC27D49EF36FAC95] , } , } ,);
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
