//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_001";
regexity::regex!(Native0, "(?:::v-|:)slotted\\(", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?:::v-|:)slotted\\(", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?:gradient|element|cross-fade|image)\\(",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?:gradient|element|cross-fade|image)\\(",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(-(js|python|csharp|java))+", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(-(js|python|csharp|java))+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "( |\\\\t|\\\\n|\\\\f|\\\\r)+",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "( |\\\\t|\\\\n|\\\\f|\\\\r)+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?: |\\\\t|\\\\n|\\\\f|\\\\r)+",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?: |\\\\t|\\\\n|\\\\f|\\\\r)+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\r?\\n|\\r\\n?", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\r?\\n|\\r\\n?", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\\\([\"'\\\\])|([\"'])", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\\\([\"'\\\\])|([\"'])", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "webpack[/\\\\]hot|webpack-dev-server[/\\\\]client|webpack-hot-middleware[/\\\\]client",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "webpack[/\\\\]hot|webpack-dev-server[/\\\\]client|webpack-hot-middleware[/\\\\]client",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "webpack[/\\\\]hot[/\\\\]|webpack-dev-server[/\\\\]client|webpack-hot-middleware[/\\\\]client",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "webpack[/\\\\]hot[/\\\\]|webpack-dev-server[/\\\\]client|webpack-hot-middleware[/\\\\]client",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\r\\n?|\\n", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\r\\n?|\\n", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[!'()~]|%20", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[!'()~]|%20", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[`\\\\]|\\$\\{", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[`\\\\]|\\$\\{", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[\\t\\n\\f\\r]|[ ][ ]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[\\t\\n\\f\\r]|[ ][ ]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[\\t\\n\\f\\r ,]|\\/\\*", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\t\\n\\f\\r ,]|\\/\\*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\"']|&quot;|&apos;", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\"']|&quot;|&apos;", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\/+|\\\\+", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\/+|\\\\+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "packages\\/expect|(jest-(circus|diff|get-type|jasmine2|matcher-utils|message-util|regex-util|snapshot))|pretty-format\\/",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "packages\\/expect|(jest-(circus|diff|get-type|jasmine2|matcher-utils|message-util|regex-util|snapshot))|pretty-format\\/",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "float|u?int", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "float|u?int", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "node_modules|astro[/\\\\]dist",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "node_modules|astro[/\\\\]dist", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "pre|xmp", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "pre|xmp", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\/|%2f", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\/|%2f", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "Load failed|fetch", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "Load failed|fetch", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\r\\n|\\n", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\r\\n|\\n", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "Firefox|Deno", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "Firefox|Deno", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "int|uint|(i|u)vec", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "int|uint|(i|u)vec", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "'|&quot;|&apos;", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "'|&quot;|&apos;", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "beta|alpha|rc", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "beta|alpha|rc", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "<script|<style|<link", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<script|<style|<link", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "MIT License|MIT license|BSD license",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "MIT License|MIT license|BSD license",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "acorn|astring|escape-html", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "acorn|astring|escape-html", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[=]|url\\(|@import", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[=]|url\\(|@import", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "alpha|beta|rc", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "alpha|beta|rc", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 892usize,
        id: "c01dd512e6de1311",
        pattern: "(?:::v-|:)slotted\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/parse.ts",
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
        index: 1095usize,
        id: "7a057ae2e282aecd",
        pattern: "(?:gradient|element|cross-fade|image)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 617usize,
        id: "bc25656988acb853",
        pattern: "(-(js|python|csharp|java))+",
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
        index: 498usize,
        id: "b8ee709a05c830c7",
        pattern: "( |\\\\t|\\\\n|\\\\f|\\\\r)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/template/transformSrcset.ts",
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
        index: 837usize,
        id: "3351cf6879f073e8",
        pattern: "(?: |\\\\t|\\\\n|\\\\f|\\\\r)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 8133usize,
        id: "5f08f245508d0c1b",
        pattern: "\\r?\\n|\\r\\n?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/formDataToStream.js",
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
        index: 7475usize,
        id: "dd8dc0465b6855cf",
        pattern: "\\\\([\"'\\\\])|([\"'])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/make-string.js",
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
        index: 13905usize,
        id: "a351b90f9e6fe3f5",
        pattern: "webpack[/\\\\]hot|webpack-dev-server[/\\\\]client|webpack-hot-middleware[/\\\\]client",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 13904usize,
        id: "578da8388e9f2dd4",
        pattern: "webpack[/\\\\]hot[/\\\\]|webpack-dev-server[/\\\\]client|webpack-hot-middleware[/\\\\]client",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/hmr/LazyCompilationPlugin.js",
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
        index: 8136usize,
        id: "354575ed819bb08c",
        pattern: "\\r\\n?|\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 5321usize,
        id: "1801872a8994388d",
        pattern: "[!'()~]|%20",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/AxiosURLSearchParams.js",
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
        index: 6125usize,
        id: "1b26069c6a3a5fae",
        pattern: "[`\\\\]|\\$\\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-html/transform/utils.ts",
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
        index: 5755usize,
        id: "c7e4bb7d047297d1",
        pattern: "[\\t\\n\\f\\r]|[ ][ ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5749usize,
        id: "e2b5cb82806067e6",
        pattern: "[\\t\\n\\f\\r ,]|\\/\\*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 5331usize,
        id: "4e4691a4e6395586",
        pattern: "[\"']|&quot;|&apos;",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/massage-ast/index.js",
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
        index: 6810usize,
        id: "28a12394343c3820",
        pattern: "\\/+|\\\\+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/commondir.ts",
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
        index: 13623usize,
        id: "971725d04aba92f0",
        pattern: "packages\\/expect|(jest-(circus|diff|get-type|jasmine2|matcher-utils|message-util|regex-util|snapshot))|pretty-format\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/buildUtils.mjs",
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
        index: 13294usize,
        id: "0575320d0c454ec0",
        pattern: "float|u?int",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/ConstNode.js",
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
        index: 13590usize,
        id: "2ffa3bfb74c77bb5",
        pattern: "node_modules|astro[/\\\\]dist",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/messages/runtime.ts",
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
        index: 13663usize,
        id: "001bfc2daf48f437",
        pattern: "pre|xmp",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 6905usize,
        id: "0d082fe1c0140c83",
        pattern: "\\/|%2f",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/version-from-tgz.js",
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
        index: 4942usize,
        id: "47a3c9394f7252c2",
        pattern: "Load failed|fetch",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/fetch.js",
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
        index: 8142usize,
        id: "4d2d056afe8ddcfd",
        pattern: "\\r\\n|\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/languageFeatures/onAutoInsert.ts",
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
        index: 4844usize,
        id: "fcc2bda586c08a7a",
        pattern: "Firefox|Deno",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgpu/nodes/WGSLNodeBuilder.js",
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
        index: 13484usize,
        id: "bedbd4154e9778b1",
        pattern: "int|uint|(i|u)vec",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 485usize,
        id: "0f6d675f6d2f7f18",
        pattern: "'|&quot;|&apos;",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/massage-ast/index.js",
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
        index: 13103usize,
        id: "1a9be330e19c481e",
        pattern: "beta|alpha|rc",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/scripts/releaseUtils.ts",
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
        index: 4458usize,
        id: "41942fd4e89739fd",
        pattern: "<script|<style|<link",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/manipulation.js",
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
        index: 4952usize,
        id: "565531ca7e2a646d",
        pattern: "MIT License|MIT license|BSD license",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 13050usize,
        id: "8380abb1bc5b7a13",
        pattern: "acorn|astring|escape-html",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
        index: 5545usize,
        id: "89d32b5b31bd42ac",
        pattern: "[=]|url\\(|@import",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlParser.js",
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
        index: 13061usize,
        id: "a89d36c3c461184e",
        pattern: "alpha|beta|rc",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/scripts/mergeChangelog.ts",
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
    fn setup_rust_c01dd512e6de1311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C01DD512E6DE1311,
        GROUP_NAME,
        "count_rust_v_slotted_c01dd512e6de1311"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c01dd512e6de1311)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c01dd512e6de1311)]
    fn rust_c01dd512e6de1311(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c01dd512e6de1311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c01dd512e6de1311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C01DD512E6DE1311,
        GROUP_NAME,
        "count_rust_v_slotted_c01dd512e6de1311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c01dd512e6de1311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c01dd512e6de1311)]
    fn reference_c01dd512e6de1311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c01dd512e6de1311"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a057ae2e282aecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A057AE2E282AECD,
        GROUP_NAME,
        "count_rust_gradient_element_cross_fade_7a057ae2e282aecd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a057ae2e282aecd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a057ae2e282aecd)]
    fn rust_7a057ae2e282aecd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a057ae2e282aecd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a057ae2e282aecd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A057AE2E282AECD,
        GROUP_NAME,
        "count_rust_gradient_element_cross_fade_7a057ae2e282aecd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a057ae2e282aecd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a057ae2e282aecd)]
    fn reference_7a057ae2e282aecd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a057ae2e282aecd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc25656988acb853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC25656988ACB853,
        GROUP_NAME,
        "count_rust_js_python_csharp_java_bc25656988acb853"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc25656988acb853)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc25656988acb853)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc25656988acb853)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc25656988acb853)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc25656988acb853)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc25656988acb853)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc25656988acb853)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc25656988acb853)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc25656988acb853)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc25656988acb853)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc25656988acb853)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc25656988acb853)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc25656988acb853)]
    fn rust_bc25656988acb853(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc25656988acb853"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc25656988acb853(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC25656988ACB853,
        GROUP_NAME,
        "count_rust_js_python_csharp_java_bc25656988acb853"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc25656988acb853)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc25656988acb853)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc25656988acb853)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc25656988acb853)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc25656988acb853)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc25656988acb853)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc25656988acb853)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc25656988acb853)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc25656988acb853)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc25656988acb853)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc25656988acb853)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc25656988acb853)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc25656988acb853)]
    fn reference_bc25656988acb853(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc25656988acb853"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8ee709a05c830c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8EE709A05C830C7,
        GROUP_NAME,
        "count_rust_t_n_f_r_b8ee709a05c830c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8ee709a05c830c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8ee709a05c830c7)]
    fn rust_b8ee709a05c830c7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8ee709a05c830c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8ee709a05c830c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8EE709A05C830C7,
        GROUP_NAME,
        "count_rust_t_n_f_r_b8ee709a05c830c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8ee709a05c830c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8ee709a05c830c7)]
    fn reference_b8ee709a05c830c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8ee709a05c830c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3351cf6879f073e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3351CF6879F073E8,
        GROUP_NAME,
        "count_rust_t_n_f_r_3351cf6879f073e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3351cf6879f073e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3351cf6879f073e8)]
    fn rust_3351cf6879f073e8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3351cf6879f073e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3351cf6879f073e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3351CF6879F073E8,
        GROUP_NAME,
        "count_rust_t_n_f_r_3351cf6879f073e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3351cf6879f073e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3351cf6879f073e8)]
    fn reference_3351cf6879f073e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3351cf6879f073e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f08f245508d0c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F08F245508D0C1B,
        GROUP_NAME,
        "count_rust_r_n_r_n_5f08f245508d0c1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f08f245508d0c1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f08f245508d0c1b)]
    fn rust_5f08f245508d0c1b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f08f245508d0c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f08f245508d0c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F08F245508D0C1B,
        GROUP_NAME,
        "count_rust_r_n_r_n_5f08f245508d0c1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f08f245508d0c1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f08f245508d0c1b)]
    fn reference_5f08f245508d0c1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f08f245508d0c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd8dc0465b6855cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD8DC0465B6855CF,
        GROUP_NAME,
        "count_rust_pattern_dd8dc0465b6855cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd8dc0465b6855cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd8dc0465b6855cf)]
    fn rust_dd8dc0465b6855cf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd8dc0465b6855cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd8dc0465b6855cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD8DC0465B6855CF,
        GROUP_NAME,
        "count_rust_pattern_dd8dc0465b6855cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd8dc0465b6855cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd8dc0465b6855cf)]
    fn reference_dd8dc0465b6855cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd8dc0465b6855cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a351b90f9e6fe3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A351B90F9E6FE3F5,
        GROUP_NAME,
        "count_rust_webpack_hot_webpack_dev_a351b90f9e6fe3f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a351b90f9e6fe3f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a351b90f9e6fe3f5)]
    fn rust_a351b90f9e6fe3f5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a351b90f9e6fe3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a351b90f9e6fe3f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A351B90F9E6FE3F5,
        GROUP_NAME,
        "count_rust_webpack_hot_webpack_dev_a351b90f9e6fe3f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a351b90f9e6fe3f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a351b90f9e6fe3f5)]
    fn reference_a351b90f9e6fe3f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a351b90f9e6fe3f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_578da8388e9f2dd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_578DA8388E9F2DD4,
        GROUP_NAME,
        "count_rust_webpack_hot_webpack_dev_578da8388e9f2dd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_578da8388e9f2dd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_578da8388e9f2dd4)]
    fn rust_578da8388e9f2dd4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_578da8388e9f2dd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_578da8388e9f2dd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_578DA8388E9F2DD4,
        GROUP_NAME,
        "count_rust_webpack_hot_webpack_dev_578da8388e9f2dd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_578da8388e9f2dd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_578da8388e9f2dd4)]
    fn reference_578da8388e9f2dd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_578da8388e9f2dd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_354575ed819bb08c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_354575ED819BB08C, GROUP_NAME, "count_rust_r_n_n_354575ed819bb08c")]
    #[bench::empty(args = (0usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_354575ed819bb08c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_354575ed819bb08c)]
    fn rust_354575ed819bb08c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_354575ed819bb08c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_354575ed819bb08c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_354575ED819BB08C,
        GROUP_NAME,
        "count_rust_r_n_n_354575ed819bb08c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_354575ed819bb08c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_354575ed819bb08c)]
    fn reference_354575ed819bb08c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_354575ed819bb08c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1801872a8994388d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1801872A8994388D, GROUP_NAME, "count_rust_20_1801872a8994388d")]
    #[bench::empty(args = (0usize), setup = setup_rust_1801872a8994388d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1801872a8994388d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1801872a8994388d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1801872a8994388d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1801872a8994388d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1801872a8994388d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1801872a8994388d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1801872a8994388d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1801872a8994388d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1801872a8994388d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1801872a8994388d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1801872a8994388d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1801872a8994388d)]
    fn rust_1801872a8994388d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1801872a8994388d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1801872a8994388d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1801872A8994388D,
        GROUP_NAME,
        "count_rust_20_1801872a8994388d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1801872a8994388d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1801872a8994388d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1801872a8994388d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1801872a8994388d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1801872a8994388d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1801872a8994388d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1801872a8994388d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1801872a8994388d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1801872a8994388d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1801872a8994388d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1801872a8994388d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1801872a8994388d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1801872a8994388d)]
    fn reference_1801872a8994388d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1801872a8994388d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b26069c6a3a5fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B26069C6A3A5FAE,
        GROUP_NAME,
        "count_rust_pattern_1b26069c6a3a5fae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b26069c6a3a5fae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b26069c6a3a5fae)]
    fn rust_1b26069c6a3a5fae(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b26069c6a3a5fae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b26069c6a3a5fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B26069C6A3A5FAE,
        GROUP_NAME,
        "count_rust_pattern_1b26069c6a3a5fae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b26069c6a3a5fae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b26069c6a3a5fae)]
    fn reference_1b26069c6a3a5fae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b26069c6a3a5fae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7e4bb7d047297d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7E4BB7D047297D1,
        GROUP_NAME,
        "count_rust_t_n_f_r_c7e4bb7d047297d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7e4bb7d047297d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7e4bb7d047297d1)]
    fn rust_c7e4bb7d047297d1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7e4bb7d047297d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7e4bb7d047297d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7E4BB7D047297D1,
        GROUP_NAME,
        "count_rust_t_n_f_r_c7e4bb7d047297d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7e4bb7d047297d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7e4bb7d047297d1)]
    fn reference_c7e4bb7d047297d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7e4bb7d047297d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2b5cb82806067e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2B5CB82806067E6,
        GROUP_NAME,
        "count_rust_t_n_f_r_e2b5cb82806067e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2b5cb82806067e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2b5cb82806067e6)]
    fn rust_e2b5cb82806067e6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2b5cb82806067e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2b5cb82806067e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2B5CB82806067E6,
        GROUP_NAME,
        "count_rust_t_n_f_r_e2b5cb82806067e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2b5cb82806067e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2b5cb82806067e6)]
    fn reference_e2b5cb82806067e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2b5cb82806067e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e4691a4e6395586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E4691A4E6395586,
        GROUP_NAME,
        "count_rust_quot_apos_4e4691a4e6395586"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e4691a4e6395586)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e4691a4e6395586)]
    fn rust_4e4691a4e6395586(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e4691a4e6395586"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e4691a4e6395586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E4691A4E6395586,
        GROUP_NAME,
        "count_rust_quot_apos_4e4691a4e6395586"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e4691a4e6395586)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e4691a4e6395586)]
    fn reference_4e4691a4e6395586(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e4691a4e6395586"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28a12394343c3820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28A12394343C3820,
        GROUP_NAME,
        "count_rust_pattern_28a12394343c3820"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28a12394343c3820)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28a12394343c3820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28a12394343c3820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28a12394343c3820)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28a12394343c3820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28a12394343c3820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28a12394343c3820)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28a12394343c3820)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28a12394343c3820)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28a12394343c3820)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28a12394343c3820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28a12394343c3820)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28a12394343c3820)]
    fn rust_28a12394343c3820(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28a12394343c3820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28a12394343c3820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28A12394343C3820,
        GROUP_NAME,
        "count_rust_pattern_28a12394343c3820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28a12394343c3820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28a12394343c3820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28a12394343c3820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28a12394343c3820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28a12394343c3820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28a12394343c3820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28a12394343c3820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28a12394343c3820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28a12394343c3820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28a12394343c3820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28a12394343c3820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28a12394343c3820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28a12394343c3820)]
    fn reference_28a12394343c3820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28a12394343c3820"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_971725d04aba92f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_971725D04ABA92F0,
        GROUP_NAME,
        "count_rust_packages_expect_jest_circus_971725d04aba92f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_971725d04aba92f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_971725d04aba92f0)]
    fn rust_971725d04aba92f0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_971725d04aba92f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_971725d04aba92f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_971725D04ABA92F0,
        GROUP_NAME,
        "count_rust_packages_expect_jest_circus_971725d04aba92f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_971725d04aba92f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_971725d04aba92f0)]
    fn reference_971725d04aba92f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_971725d04aba92f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0575320d0c454ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0575320D0C454EC0,
        GROUP_NAME,
        "count_rust_float_u_int_0575320d0c454ec0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0575320d0c454ec0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0575320d0c454ec0)]
    fn rust_0575320d0c454ec0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0575320d0c454ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0575320d0c454ec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0575320D0C454EC0,
        GROUP_NAME,
        "count_rust_float_u_int_0575320d0c454ec0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0575320d0c454ec0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0575320d0c454ec0)]
    fn reference_0575320d0c454ec0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0575320d0c454ec0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ffa3bfb74c77bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FFA3BFB74C77BB5,
        GROUP_NAME,
        "count_rust_node_modules_astro_dist_2ffa3bfb74c77bb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ffa3bfb74c77bb5)]
    fn rust_2ffa3bfb74c77bb5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ffa3bfb74c77bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ffa3bfb74c77bb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FFA3BFB74C77BB5,
        GROUP_NAME,
        "count_rust_node_modules_astro_dist_2ffa3bfb74c77bb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ffa3bfb74c77bb5)]
    fn reference_2ffa3bfb74c77bb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ffa3bfb74c77bb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_001bfc2daf48f437(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_001BFC2DAF48F437,
        GROUP_NAME,
        "count_rust_pre_xmp_001bfc2daf48f437"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::space_run(args = (8usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::alternating(args = (10usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_001bfc2daf48f437)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_001bfc2daf48f437)]
    fn rust_001bfc2daf48f437(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_001bfc2daf48f437"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_001bfc2daf48f437(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_001BFC2DAF48F437,
        GROUP_NAME,
        "count_rust_pre_xmp_001bfc2daf48f437"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_001bfc2daf48f437)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_001bfc2daf48f437)]
    fn reference_001bfc2daf48f437(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_001bfc2daf48f437"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d082fe1c0140c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0D082FE1C0140C83, GROUP_NAME, "count_rust_2f_0d082fe1c0140c83")]
    #[bench::empty(args = (0usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d082fe1c0140c83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d082fe1c0140c83)]
    fn rust_0d082fe1c0140c83(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d082fe1c0140c83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d082fe1c0140c83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D082FE1C0140C83,
        GROUP_NAME,
        "count_rust_2f_0d082fe1c0140c83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d082fe1c0140c83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d082fe1c0140c83)]
    fn reference_0d082fe1c0140c83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d082fe1c0140c83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47a3c9394f7252c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47A3C9394F7252C2,
        GROUP_NAME,
        "count_rust_load_failed_fetch_47a3c9394f7252c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47a3c9394f7252c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47a3c9394f7252c2)]
    fn rust_47a3c9394f7252c2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47a3c9394f7252c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47a3c9394f7252c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47A3C9394F7252C2,
        GROUP_NAME,
        "count_rust_load_failed_fetch_47a3c9394f7252c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47a3c9394f7252c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47a3c9394f7252c2)]
    fn reference_47a3c9394f7252c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47a3c9394f7252c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d2d056afe8ddcfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4D2D056AFE8DDCFD, GROUP_NAME, "count_rust_r_n_n_4d2d056afe8ddcfd")]
    #[bench::empty(args = (0usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d2d056afe8ddcfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d2d056afe8ddcfd)]
    fn rust_4d2d056afe8ddcfd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d2d056afe8ddcfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d2d056afe8ddcfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D2D056AFE8DDCFD,
        GROUP_NAME,
        "count_rust_r_n_n_4d2d056afe8ddcfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d2d056afe8ddcfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d2d056afe8ddcfd)]
    fn reference_4d2d056afe8ddcfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d2d056afe8ddcfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcc2bda586c08a7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCC2BDA586C08A7A,
        GROUP_NAME,
        "count_rust_firefox_deno_fcc2bda586c08a7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcc2bda586c08a7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcc2bda586c08a7a)]
    fn rust_fcc2bda586c08a7a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcc2bda586c08a7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcc2bda586c08a7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCC2BDA586C08A7A,
        GROUP_NAME,
        "count_rust_firefox_deno_fcc2bda586c08a7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcc2bda586c08a7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcc2bda586c08a7a)]
    fn reference_fcc2bda586c08a7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcc2bda586c08a7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bedbd4154e9778b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEDBD4154E9778B1,
        GROUP_NAME,
        "count_rust_int_uint_i_u_bedbd4154e9778b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bedbd4154e9778b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bedbd4154e9778b1)]
    fn rust_bedbd4154e9778b1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bedbd4154e9778b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bedbd4154e9778b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEDBD4154E9778B1,
        GROUP_NAME,
        "count_rust_int_uint_i_u_bedbd4154e9778b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bedbd4154e9778b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bedbd4154e9778b1)]
    fn reference_bedbd4154e9778b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bedbd4154e9778b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f6d675f6d2f7f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F6D675F6D2F7F18,
        GROUP_NAME,
        "count_rust_quot_apos_0f6d675f6d2f7f18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f6d675f6d2f7f18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f6d675f6d2f7f18)]
    fn rust_0f6d675f6d2f7f18(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f6d675f6d2f7f18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f6d675f6d2f7f18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F6D675F6D2F7F18,
        GROUP_NAME,
        "count_rust_quot_apos_0f6d675f6d2f7f18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f6d675f6d2f7f18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f6d675f6d2f7f18)]
    fn reference_0f6d675f6d2f7f18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f6d675f6d2f7f18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a9be330e19c481e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A9BE330E19C481E,
        GROUP_NAME,
        "count_rust_beta_alpha_rc_1a9be330e19c481e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a9be330e19c481e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a9be330e19c481e)]
    fn rust_1a9be330e19c481e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a9be330e19c481e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a9be330e19c481e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A9BE330E19C481E,
        GROUP_NAME,
        "count_rust_beta_alpha_rc_1a9be330e19c481e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a9be330e19c481e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a9be330e19c481e)]
    fn reference_1a9be330e19c481e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a9be330e19c481e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41942fd4e89739fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41942FD4E89739FD,
        GROUP_NAME,
        "count_rust_script_style_link_41942fd4e89739fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41942fd4e89739fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41942fd4e89739fd)]
    fn rust_41942fd4e89739fd(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41942fd4e89739fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41942fd4e89739fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41942FD4E89739FD,
        GROUP_NAME,
        "count_rust_script_style_link_41942fd4e89739fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41942fd4e89739fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41942fd4e89739fd)]
    fn reference_41942fd4e89739fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41942fd4e89739fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_565531ca7e2a646d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_565531CA7E2A646D,
        GROUP_NAME,
        "count_rust_mit_license_mit_license_565531ca7e2a646d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_565531ca7e2a646d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_565531ca7e2a646d)]
    fn rust_565531ca7e2a646d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_565531ca7e2a646d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_565531ca7e2a646d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_565531CA7E2A646D,
        GROUP_NAME,
        "count_rust_mit_license_mit_license_565531ca7e2a646d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_565531ca7e2a646d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_565531ca7e2a646d)]
    fn reference_565531ca7e2a646d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_565531ca7e2a646d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8380abb1bc5b7a13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8380ABB1BC5B7A13,
        GROUP_NAME,
        "count_rust_acorn_astring_escape_html_8380abb1bc5b7a13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8380abb1bc5b7a13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8380abb1bc5b7a13)]
    fn rust_8380abb1bc5b7a13(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8380abb1bc5b7a13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8380abb1bc5b7a13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8380ABB1BC5B7A13,
        GROUP_NAME,
        "count_rust_acorn_astring_escape_html_8380abb1bc5b7a13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8380abb1bc5b7a13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8380abb1bc5b7a13)]
    fn reference_8380abb1bc5b7a13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8380abb1bc5b7a13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89d32b5b31bd42ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89D32B5B31BD42AC,
        GROUP_NAME,
        "count_rust_url_import_89d32b5b31bd42ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89d32b5b31bd42ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89d32b5b31bd42ac)]
    fn rust_89d32b5b31bd42ac(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89d32b5b31bd42ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89d32b5b31bd42ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89D32B5B31BD42AC,
        GROUP_NAME,
        "count_rust_url_import_89d32b5b31bd42ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89d32b5b31bd42ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89d32b5b31bd42ac)]
    fn reference_89d32b5b31bd42ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89d32b5b31bd42ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a89d36c3c461184e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A89D36C3C461184E,
        GROUP_NAME,
        "count_rust_alpha_beta_rc_a89d36c3c461184e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a89d36c3c461184e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a89d36c3c461184e)]
    fn rust_a89d36c3c461184e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a89d36c3c461184e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a89d36c3c461184e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A89D36C3C461184E,
        GROUP_NAME,
        "count_rust_alpha_beta_rc_a89d36c3c461184e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a89d36c3c461184e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a89d36c3c461184e)]
    fn reference_a89d36c3c461184e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a89d36c3c461184e"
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
                criterion::BenchmarkId::new(RUST_C01DD512E6DE1311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c01dd512e6de1311(regime);
                    bencher.iter(|| rust_c01dd512e6de1311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C01DD512E6DE1311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c01dd512e6de1311(regime);
                    bencher.iter(|| reference_c01dd512e6de1311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A057AE2E282AECD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a057ae2e282aecd(regime);
                    bencher.iter(|| rust_7a057ae2e282aecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A057AE2E282AECD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a057ae2e282aecd(regime);
                    bencher.iter(|| reference_7a057ae2e282aecd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC25656988ACB853.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc25656988acb853(regime);
                    bencher.iter(|| rust_bc25656988acb853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC25656988ACB853.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc25656988acb853(regime);
                    bencher.iter(|| reference_bc25656988acb853(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8EE709A05C830C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8ee709a05c830c7(regime);
                    bencher.iter(|| rust_b8ee709a05c830c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8EE709A05C830C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8ee709a05c830c7(regime);
                    bencher.iter(|| reference_b8ee709a05c830c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3351CF6879F073E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3351cf6879f073e8(regime);
                    bencher.iter(|| rust_3351cf6879f073e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3351CF6879F073E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3351cf6879f073e8(regime);
                    bencher.iter(|| reference_3351cf6879f073e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F08F245508D0C1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f08f245508d0c1b(regime);
                    bencher.iter(|| rust_5f08f245508d0c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F08F245508D0C1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f08f245508d0c1b(regime);
                    bencher.iter(|| reference_5f08f245508d0c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD8DC0465B6855CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd8dc0465b6855cf(regime);
                    bencher.iter(|| rust_dd8dc0465b6855cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD8DC0465B6855CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd8dc0465b6855cf(regime);
                    bencher.iter(|| reference_dd8dc0465b6855cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A351B90F9E6FE3F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a351b90f9e6fe3f5(regime);
                    bencher.iter(|| rust_a351b90f9e6fe3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A351B90F9E6FE3F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a351b90f9e6fe3f5(regime);
                    bencher.iter(|| reference_a351b90f9e6fe3f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_578DA8388E9F2DD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_578da8388e9f2dd4(regime);
                    bencher.iter(|| rust_578da8388e9f2dd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_578DA8388E9F2DD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_578da8388e9f2dd4(regime);
                    bencher.iter(|| reference_578da8388e9f2dd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_354575ED819BB08C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_354575ed819bb08c(regime);
                    bencher.iter(|| rust_354575ed819bb08c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_354575ED819BB08C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_354575ed819bb08c(regime);
                    bencher.iter(|| reference_354575ed819bb08c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1801872A8994388D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1801872a8994388d(regime);
                    bencher.iter(|| rust_1801872a8994388d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1801872A8994388D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1801872a8994388d(regime);
                    bencher.iter(|| reference_1801872a8994388d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B26069C6A3A5FAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b26069c6a3a5fae(regime);
                    bencher.iter(|| rust_1b26069c6a3a5fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B26069C6A3A5FAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b26069c6a3a5fae(regime);
                    bencher.iter(|| reference_1b26069c6a3a5fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7E4BB7D047297D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7e4bb7d047297d1(regime);
                    bencher.iter(|| rust_c7e4bb7d047297d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7E4BB7D047297D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7e4bb7d047297d1(regime);
                    bencher.iter(|| reference_c7e4bb7d047297d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2B5CB82806067E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2b5cb82806067e6(regime);
                    bencher.iter(|| rust_e2b5cb82806067e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2B5CB82806067E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2b5cb82806067e6(regime);
                    bencher.iter(|| reference_e2b5cb82806067e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E4691A4E6395586.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e4691a4e6395586(regime);
                    bencher.iter(|| rust_4e4691a4e6395586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E4691A4E6395586.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e4691a4e6395586(regime);
                    bencher.iter(|| reference_4e4691a4e6395586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28A12394343C3820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28a12394343c3820(regime);
                    bencher.iter(|| rust_28a12394343c3820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28A12394343C3820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28a12394343c3820(regime);
                    bencher.iter(|| reference_28a12394343c3820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_971725D04ABA92F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_971725d04aba92f0(regime);
                    bencher.iter(|| rust_971725d04aba92f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_971725D04ABA92F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_971725d04aba92f0(regime);
                    bencher.iter(|| reference_971725d04aba92f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0575320D0C454EC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0575320d0c454ec0(regime);
                    bencher.iter(|| rust_0575320d0c454ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0575320D0C454EC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0575320d0c454ec0(regime);
                    bencher.iter(|| reference_0575320d0c454ec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FFA3BFB74C77BB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ffa3bfb74c77bb5(regime);
                    bencher.iter(|| rust_2ffa3bfb74c77bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FFA3BFB74C77BB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ffa3bfb74c77bb5(regime);
                    bencher.iter(|| reference_2ffa3bfb74c77bb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_001BFC2DAF48F437.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_001bfc2daf48f437(regime);
                    bencher.iter(|| rust_001bfc2daf48f437(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_001BFC2DAF48F437.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_001bfc2daf48f437(regime);
                    bencher.iter(|| reference_001bfc2daf48f437(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D082FE1C0140C83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d082fe1c0140c83(regime);
                    bencher.iter(|| rust_0d082fe1c0140c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D082FE1C0140C83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d082fe1c0140c83(regime);
                    bencher.iter(|| reference_0d082fe1c0140c83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47A3C9394F7252C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47a3c9394f7252c2(regime);
                    bencher.iter(|| rust_47a3c9394f7252c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47A3C9394F7252C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47a3c9394f7252c2(regime);
                    bencher.iter(|| reference_47a3c9394f7252c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D2D056AFE8DDCFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d2d056afe8ddcfd(regime);
                    bencher.iter(|| rust_4d2d056afe8ddcfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D2D056AFE8DDCFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d2d056afe8ddcfd(regime);
                    bencher.iter(|| reference_4d2d056afe8ddcfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCC2BDA586C08A7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcc2bda586c08a7a(regime);
                    bencher.iter(|| rust_fcc2bda586c08a7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCC2BDA586C08A7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcc2bda586c08a7a(regime);
                    bencher.iter(|| reference_fcc2bda586c08a7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEDBD4154E9778B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bedbd4154e9778b1(regime);
                    bencher.iter(|| rust_bedbd4154e9778b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEDBD4154E9778B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bedbd4154e9778b1(regime);
                    bencher.iter(|| reference_bedbd4154e9778b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F6D675F6D2F7F18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f6d675f6d2f7f18(regime);
                    bencher.iter(|| rust_0f6d675f6d2f7f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F6D675F6D2F7F18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f6d675f6d2f7f18(regime);
                    bencher.iter(|| reference_0f6d675f6d2f7f18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A9BE330E19C481E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a9be330e19c481e(regime);
                    bencher.iter(|| rust_1a9be330e19c481e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A9BE330E19C481E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a9be330e19c481e(regime);
                    bencher.iter(|| reference_1a9be330e19c481e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41942FD4E89739FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41942fd4e89739fd(regime);
                    bencher.iter(|| rust_41942fd4e89739fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41942FD4E89739FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41942fd4e89739fd(regime);
                    bencher.iter(|| reference_41942fd4e89739fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_565531CA7E2A646D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_565531ca7e2a646d(regime);
                    bencher.iter(|| rust_565531ca7e2a646d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_565531CA7E2A646D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_565531ca7e2a646d(regime);
                    bencher.iter(|| reference_565531ca7e2a646d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8380ABB1BC5B7A13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8380abb1bc5b7a13(regime);
                    bencher.iter(|| rust_8380abb1bc5b7a13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8380ABB1BC5B7A13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8380abb1bc5b7a13(regime);
                    bencher.iter(|| reference_8380abb1bc5b7a13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89D32B5B31BD42AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89d32b5b31bd42ac(regime);
                    bencher.iter(|| rust_89d32b5b31bd42ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89D32B5B31BD42AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89d32b5b31bd42ac(regime);
                    bencher.iter(|| reference_89d32b5b31bd42ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A89D36C3C461184E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a89d36c3c461184e(regime);
                    bencher.iter(|| rust_a89d36c3c461184e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A89D36C3C461184E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a89d36c3c461184e(regime);
                    bencher.iter(|| reference_a89d36c3c461184e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C01DD512E6DE1311 , REFERENCE_C01DD512E6DE1311 , RUST_7A057AE2E282AECD , REFERENCE_7A057AE2E282AECD , RUST_BC25656988ACB853 , REFERENCE_BC25656988ACB853 , RUST_B8EE709A05C830C7 , REFERENCE_B8EE709A05C830C7 , RUST_3351CF6879F073E8 , REFERENCE_3351CF6879F073E8 , RUST_5F08F245508D0C1B , REFERENCE_5F08F245508D0C1B , RUST_DD8DC0465B6855CF , REFERENCE_DD8DC0465B6855CF , RUST_A351B90F9E6FE3F5 , REFERENCE_A351B90F9E6FE3F5 , RUST_578DA8388E9F2DD4 , REFERENCE_578DA8388E9F2DD4 , RUST_354575ED819BB08C , REFERENCE_354575ED819BB08C , RUST_1801872A8994388D , REFERENCE_1801872A8994388D , RUST_1B26069C6A3A5FAE , REFERENCE_1B26069C6A3A5FAE , RUST_C7E4BB7D047297D1 , REFERENCE_C7E4BB7D047297D1 , RUST_E2B5CB82806067E6 , REFERENCE_E2B5CB82806067E6 , RUST_4E4691A4E6395586 , REFERENCE_4E4691A4E6395586 , RUST_28A12394343C3820 , REFERENCE_28A12394343C3820 , RUST_971725D04ABA92F0 , REFERENCE_971725D04ABA92F0 , RUST_0575320D0C454EC0 , REFERENCE_0575320D0C454EC0 , RUST_2FFA3BFB74C77BB5 , REFERENCE_2FFA3BFB74C77BB5 , RUST_001BFC2DAF48F437 , REFERENCE_001BFC2DAF48F437 , RUST_0D082FE1C0140C83 , REFERENCE_0D082FE1C0140C83 , RUST_47A3C9394F7252C2 , REFERENCE_47A3C9394F7252C2 , RUST_4D2D056AFE8DDCFD , REFERENCE_4D2D056AFE8DDCFD , RUST_FCC2BDA586C08A7A , REFERENCE_FCC2BDA586C08A7A , RUST_BEDBD4154E9778B1 , REFERENCE_BEDBD4154E9778B1 , RUST_0F6D675F6D2F7F18 , REFERENCE_0F6D675F6D2F7F18 , RUST_1A9BE330E19C481E , REFERENCE_1A9BE330E19C481E , RUST_41942FD4E89739FD , REFERENCE_41942FD4E89739FD , RUST_565531CA7E2A646D , REFERENCE_565531CA7E2A646D , RUST_8380ABB1BC5B7A13 , REFERENCE_8380ABB1BC5B7A13 , RUST_89D32B5B31BD42AC , REFERENCE_89D32B5B31BD42AC , RUST_A89D36C3C461184E , REFERENCE_A89D36C3C461184E] , } , } ,);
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
