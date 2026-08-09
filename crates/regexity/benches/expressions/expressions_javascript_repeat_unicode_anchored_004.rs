//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_004";
regexity::regex!(Native0, "^.*?\\.(.+?)\\.node$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^.*?\\.(.+?)\\.node$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^.*?\\/pages\\/", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^.*?\\/pages\\/", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*?\\n", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*?\\n", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^([\\s\\S])*!", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([\\s\\S])*!", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(async)*\\s*(?:[$_\\p{ID_Start}])(?:[$\\u200C\\u200D\\p{ID_Continue}])*\\s*=>",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(async)*\\s*(?:[$_\\p{ID_Start}])(?:[$\\u200C\\u200D\\p{ID_Continue}])*\\s*=>",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(async )*function\\s*\\*\\s*",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(async )*function\\s*\\*\\s*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[\\x20\\t]*\\/\\/[@#] sourceURL=\\s{0,10}(\\S*?)\\s{0,10}$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[\\x20\\t]*\\/\\/[@#] sourceURL=\\s{0,10}(\\S*?)\\s{0,10}$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^[ \\t]*#include +<([\\w\\d./]+)>",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[ \\t]*#include +<([\\w\\d./]+)>", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\s*(-?[\\d.]+)([^\\s]*)\\s*$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\s*(-?[\\d.]+)([^\\s]*)\\s*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^\\s*(?<numberText>\\d+)(\\.|\\))(?<leadingSpaces>\\s*)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^\\s*(?<numberText>\\d+)(\\.|\\))(?<leadingSpaces>\\s*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\s*", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\s*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[;\\s]*", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[;\\s]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[^/]*$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[^/]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\w*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\w*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\s*$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\s*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[\\s(]*$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[\\s(]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^.*[\\\\/]", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^.*[\\\\/]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*(?:#|@)__PURE__\\s*$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*(?:#|@)__PURE__\\s*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\\s*[#@]__NO_SIDE_EFFECTS__\\s*$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*[#@]__NO_SIDE_EFFECTS__\\s*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\s*[^:/?#\\s]+:\\/\\/[^?#]",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\s*[^:/?#\\s]+:\\/\\/[^?#]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\w* +(\\w:) +([^ ]+)\\s", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\w* +(\\w:) +([^ ]+)\\s", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*-+", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*-+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[\\w-]*\\s*\\(", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[\\w-]*\\s*\\(", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\s*:?\\s*", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\s*:?\\s*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[^\\n]*\\n(.*)$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[^\\n]*\\n(.*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\s*`(.*)`\\s*$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\s*`(.*)`\\s*$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[^\\S\\n]*\\n", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[^\\S\\n]*\\n", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^.*packages\\/", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^.*packages\\/", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\s* ", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s* ", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s*<", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*<", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^.*zipfile:\\/", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^.*zipfile:\\/", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\s*\\{", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\s*\\{", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10384usize,
        id: "fab423027d11ce73",
        pattern: "^.*?\\.(.+?)\\.node$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/scripts/build-native.js",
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
        index: 10387usize,
        id: "6f71a84716cfeac0",
        pattern: "^.*?\\/pages\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-utils/index.ts",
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
        index: 12149usize,
        id: "abb28dcaf3d1775d",
        pattern: "^\\s*?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/indent.js",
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
        index: 9730usize,
        id: "81e6589c608525ab",
        pattern: "^([\\s\\S])*!",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 10108usize,
        id: "69ef416774bdb6ac",
        pattern: "^(async)*\\s*(?:[$_\\p{ID_Start}])(?:[$\\u200C\\u200D\\p{ID_Continue}])*\\s*=>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/util/Function.ts",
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
        index: 10107usize,
        id: "e645de25bb857d20",
        pattern: "^(async )*function\\s*\\*\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/util/Function.ts",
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
        index: 11313usize,
        id: "50cc5f823a3bfbf8",
        pattern: "^[\\x20\\t]*\\/\\/[@#] sourceURL=\\s{0,10}(\\S*?)\\s{0,10}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/common/util.ts",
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
        index: 10917usize,
        id: "abb21b41372a25d1",
        pattern: "^[ \\t]*#include +<([\\w\\d./]+)>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl/WebGLProgram.js",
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
        index: 12047usize,
        id: "60105b9f0c929697",
        pattern: "^\\s*(-?[\\d.]+)([^\\s]*)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/transition/index.js",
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
        index: 12073usize,
        id: "5d0d193ce16dfe5d",
        pattern: "^\\s*(?<numberText>\\d+)(\\.|\\))(?<leadingSpaces>\\s*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities.js",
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
        index: 12018usize,
        id: "29b5fd4e5875d6c2",
        pattern: "^\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/callLog.ts",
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
        index: 11136usize,
        id: "5d5cd2276b21b819",
        pattern: "^[;\\s]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/html/css/parse-inline-styles.ts",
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
        index: 11354usize,
        id: "02444a7fafd7e8be",
        pattern: "^[^/]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 12299usize,
        id: "33a4be203cca531e",
        pattern: "^\\w*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 12032usize,
        id: "56145220503c28d2",
        pattern: "^\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/max-lines-per-function.js",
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
        index: 11267usize,
        id: "c4755e524086c8d6",
        pattern: "^[\\s(]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/main/comments/attach.js",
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
        index: 10390usize,
        id: "08d1910665d47bf6",
        pattern: "^.*[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 12052usize,
        id: "b251d06b7bd85462",
        pattern: "^\\s*(?:#|@)__PURE__\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/magicComment.js",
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
        index: 12171usize,
        id: "c580229ab230ec40",
        pattern: "^\\s*[#@]__NO_SIDE_EFFECTS__\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/magicComment.js",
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
        index: 12178usize,
        id: "61fd4172efaf504b",
        pattern: "^\\s*[^:/?#\\s]+:\\/\\/[^?#]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/capitalized-comments.js",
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
        index: 12298usize,
        id: "550fcfba91e27baf",
        pattern: "^\\w* +(\\w:) +([^ ]+)\\s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 12124usize,
        id: "80cf0de8565383c2",
        pattern: "^\\s*-+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/astro.ts",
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
        index: 11288usize,
        id: "852a5e64c2d7370a",
        pattern: "^[\\w-]*\\s*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/variants.ts",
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
        index: 12132usize,
        id: "73eec062407494e6",
        pattern: "^\\s*:?\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/loc.js",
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
        index: 11386usize,
        id: "2ce6871c08e401b0",
        pattern: "^[^\\n]*\\n(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/utilities.js",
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
        index: 12212usize,
        id: "5b0a1dc5bafb788c",
        pattern: "^\\s*`(.*)`\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importAnalysis.ts",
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
        index: 11382usize,
        id: "2e0ca820ba37a1d2",
        pattern: "^[^\\S\\n]*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed.js",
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
        index: 10399usize,
        id: "47c676e942259b49",
        pattern: "^.*packages\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/benchmarking/compare/profile-diff.mjs",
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
        index: 12020usize,
        id: "56144e20503c2206",
        pattern: "^\\s* ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 12133usize,
        id: "56146a20503c519a",
        pattern: "^\\s*<",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10402usize,
        id: "6f63c8df9406e2b9",
        pattern: "^.*zipfile:\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 12209usize,
        id: "7fbb35e85568abb3",
        pattern: "^\\s*\\{",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/mcp/config.ts",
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
    fn setup_native_fab423027d11ce73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAB423027D11CE73,
        GROUP_NAME,
        "count_javascript_node_fab423027d11ce73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fab423027d11ce73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fab423027d11ce73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fab423027d11ce73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fab423027d11ce73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fab423027d11ce73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fab423027d11ce73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fab423027d11ce73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fab423027d11ce73)]
    #[bench::space_run(args = (8usize), setup = setup_native_fab423027d11ce73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fab423027d11ce73)]
    #[bench::alternating(args = (10usize), setup = setup_native_fab423027d11ce73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fab423027d11ce73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fab423027d11ce73)]
    fn native_fab423027d11ce73(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fab423027d11ce73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fab423027d11ce73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FAB423027D11CE73, GROUP_NAME, "count_rust_node_fab423027d11ce73")]
    #[bench::empty(args = (0usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fab423027d11ce73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fab423027d11ce73)]
    fn rust_fab423027d11ce73(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fab423027d11ce73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fab423027d11ce73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAB423027D11CE73,
        GROUP_NAME,
        "count_rust_node_fab423027d11ce73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fab423027d11ce73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fab423027d11ce73)]
    fn reference_fab423027d11ce73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fab423027d11ce73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f71a84716cfeac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F71A84716CFEAC0,
        GROUP_NAME,
        "count_javascript_pages_6f71a84716cfeac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f71a84716cfeac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f71a84716cfeac0)]
    fn native_6f71a84716cfeac0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f71a84716cfeac0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f71a84716cfeac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F71A84716CFEAC0, GROUP_NAME, "count_rust_pages_6f71a84716cfeac0")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f71a84716cfeac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f71a84716cfeac0)]
    fn rust_6f71a84716cfeac0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f71a84716cfeac0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f71a84716cfeac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F71A84716CFEAC0,
        GROUP_NAME,
        "count_rust_pages_6f71a84716cfeac0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f71a84716cfeac0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f71a84716cfeac0)]
    fn reference_6f71a84716cfeac0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f71a84716cfeac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abb28dcaf3d1775d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABB28DCAF3D1775D,
        GROUP_NAME,
        "count_javascript_s_n_abb28dcaf3d1775d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::space_run(args = (8usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::alternating(args = (10usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abb28dcaf3d1775d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abb28dcaf3d1775d)]
    fn native_abb28dcaf3d1775d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abb28dcaf3d1775d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abb28dcaf3d1775d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ABB28DCAF3D1775D, GROUP_NAME, "count_rust_s_n_abb28dcaf3d1775d")]
    #[bench::empty(args = (0usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abb28dcaf3d1775d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abb28dcaf3d1775d)]
    fn rust_abb28dcaf3d1775d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abb28dcaf3d1775d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abb28dcaf3d1775d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABB28DCAF3D1775D,
        GROUP_NAME,
        "count_rust_s_n_abb28dcaf3d1775d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abb28dcaf3d1775d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abb28dcaf3d1775d)]
    fn reference_abb28dcaf3d1775d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abb28dcaf3d1775d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81e6589c608525ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81E6589C608525AB,
        GROUP_NAME,
        "count_javascript_s_s_81e6589c608525ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81e6589c608525ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81e6589c608525ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81e6589c608525ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81e6589c608525ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81e6589c608525ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81e6589c608525ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81e6589c608525ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81e6589c608525ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_81e6589c608525ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81e6589c608525ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_81e6589c608525ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81e6589c608525ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81e6589c608525ab)]
    fn native_81e6589c608525ab(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81e6589c608525ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81e6589c608525ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81E6589C608525AB, GROUP_NAME, "count_rust_s_s_81e6589c608525ab")]
    #[bench::empty(args = (0usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81e6589c608525ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81e6589c608525ab)]
    fn rust_81e6589c608525ab(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81e6589c608525ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81e6589c608525ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81E6589C608525AB,
        GROUP_NAME,
        "count_rust_s_s_81e6589c608525ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81e6589c608525ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81e6589c608525ab)]
    fn reference_81e6589c608525ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81e6589c608525ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69ef416774bdb6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69EF416774BDB6AC,
        GROUP_NAME,
        "count_javascript_async_s_p_id_69ef416774bdb6ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69ef416774bdb6ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69ef416774bdb6ac)]
    fn native_69ef416774bdb6ac(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69ef416774bdb6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69ef416774bdb6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69EF416774BDB6AC,
        GROUP_NAME,
        "count_rust_async_s_p_id_69ef416774bdb6ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69ef416774bdb6ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69ef416774bdb6ac)]
    fn rust_69ef416774bdb6ac(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69ef416774bdb6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69ef416774bdb6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69EF416774BDB6AC,
        GROUP_NAME,
        "count_rust_async_s_p_id_69ef416774bdb6ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69ef416774bdb6ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69ef416774bdb6ac)]
    fn reference_69ef416774bdb6ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69ef416774bdb6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e645de25bb857d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E645DE25BB857D20,
        GROUP_NAME,
        "count_javascript_async_function_s_s_e645de25bb857d20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e645de25bb857d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e645de25bb857d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e645de25bb857d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e645de25bb857d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e645de25bb857d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e645de25bb857d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e645de25bb857d20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e645de25bb857d20)]
    #[bench::space_run(args = (8usize), setup = setup_native_e645de25bb857d20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e645de25bb857d20)]
    #[bench::alternating(args = (10usize), setup = setup_native_e645de25bb857d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e645de25bb857d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e645de25bb857d20)]
    fn native_e645de25bb857d20(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e645de25bb857d20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e645de25bb857d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E645DE25BB857D20,
        GROUP_NAME,
        "count_rust_async_function_s_s_e645de25bb857d20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e645de25bb857d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e645de25bb857d20)]
    fn rust_e645de25bb857d20(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e645de25bb857d20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e645de25bb857d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E645DE25BB857D20,
        GROUP_NAME,
        "count_rust_async_function_s_s_e645de25bb857d20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e645de25bb857d20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e645de25bb857d20)]
    fn reference_e645de25bb857d20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e645de25bb857d20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50cc5f823a3bfbf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50CC5F823A3BFBF8,
        GROUP_NAME,
        "count_javascript_x20_t_sourceurl_s_50cc5f823a3bfbf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::space_run(args = (8usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::alternating(args = (10usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50cc5f823a3bfbf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50cc5f823a3bfbf8)]
    fn native_50cc5f823a3bfbf8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50cc5f823a3bfbf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50cc5f823a3bfbf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50CC5F823A3BFBF8,
        GROUP_NAME,
        "count_rust_x20_t_sourceurl_s_50cc5f823a3bfbf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50cc5f823a3bfbf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50cc5f823a3bfbf8)]
    fn rust_50cc5f823a3bfbf8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50cc5f823a3bfbf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50cc5f823a3bfbf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50CC5F823A3BFBF8,
        GROUP_NAME,
        "count_rust_x20_t_sourceurl_s_50cc5f823a3bfbf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50cc5f823a3bfbf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50cc5f823a3bfbf8)]
    fn reference_50cc5f823a3bfbf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50cc5f823a3bfbf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abb21b41372a25d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABB21B41372A25D1,
        GROUP_NAME,
        "count_javascript_t_include_w_d_abb21b41372a25d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abb21b41372a25d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abb21b41372a25d1)]
    fn native_abb21b41372a25d1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abb21b41372a25d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abb21b41372a25d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABB21B41372A25D1,
        GROUP_NAME,
        "count_rust_t_include_w_d_abb21b41372a25d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abb21b41372a25d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abb21b41372a25d1)]
    fn rust_abb21b41372a25d1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abb21b41372a25d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abb21b41372a25d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABB21B41372A25D1,
        GROUP_NAME,
        "count_rust_t_include_w_d_abb21b41372a25d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abb21b41372a25d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abb21b41372a25d1)]
    fn reference_abb21b41372a25d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abb21b41372a25d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60105b9f0c929697(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60105B9F0C929697,
        GROUP_NAME,
        "count_javascript_s_d_s_s_60105b9f0c929697"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60105b9f0c929697)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60105b9f0c929697)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60105b9f0c929697)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60105b9f0c929697)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60105b9f0c929697)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60105b9f0c929697)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60105b9f0c929697)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60105b9f0c929697)]
    #[bench::space_run(args = (8usize), setup = setup_native_60105b9f0c929697)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60105b9f0c929697)]
    #[bench::alternating(args = (10usize), setup = setup_native_60105b9f0c929697)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60105b9f0c929697)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60105b9f0c929697)]
    fn native_60105b9f0c929697(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60105b9f0c929697"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60105b9f0c929697(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60105B9F0C929697,
        GROUP_NAME,
        "count_rust_s_d_s_s_60105b9f0c929697"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60105b9f0c929697)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60105b9f0c929697)]
    fn rust_60105b9f0c929697(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60105b9f0c929697"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60105b9f0c929697(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60105B9F0C929697,
        GROUP_NAME,
        "count_rust_s_d_s_s_60105b9f0c929697"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60105b9f0c929697)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60105b9f0c929697)]
    fn reference_60105b9f0c929697(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60105b9f0c929697"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d0d193ce16dfe5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D0D193CE16DFE5D,
        GROUP_NAME,
        "count_javascript_s_numbertext_d_leadingspaces_5d0d193ce16dfe5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d0d193ce16dfe5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d0d193ce16dfe5d)]
    fn native_5d0d193ce16dfe5d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d0d193ce16dfe5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d0d193ce16dfe5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D0D193CE16DFE5D,
        GROUP_NAME,
        "count_rust_s_numbertext_d_leadingspaces_5d0d193ce16dfe5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d0d193ce16dfe5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d0d193ce16dfe5d)]
    fn rust_5d0d193ce16dfe5d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d0d193ce16dfe5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d0d193ce16dfe5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D0D193CE16DFE5D,
        GROUP_NAME,
        "count_rust_s_numbertext_d_leadingspaces_5d0d193ce16dfe5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d0d193ce16dfe5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d0d193ce16dfe5d)]
    fn reference_5d0d193ce16dfe5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d0d193ce16dfe5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29b5fd4e5875d6c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29B5FD4E5875D6C2,
        GROUP_NAME,
        "count_javascript_s_29b5fd4e5875d6c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29b5fd4e5875d6c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29b5fd4e5875d6c2)]
    fn native_29b5fd4e5875d6c2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29b5fd4e5875d6c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29b5fd4e5875d6c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29B5FD4E5875D6C2, GROUP_NAME, "count_rust_s_29b5fd4e5875d6c2")]
    #[bench::empty(args = (0usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29b5fd4e5875d6c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29b5fd4e5875d6c2)]
    fn rust_29b5fd4e5875d6c2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29b5fd4e5875d6c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29b5fd4e5875d6c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29B5FD4E5875D6C2,
        GROUP_NAME,
        "count_rust_s_29b5fd4e5875d6c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29b5fd4e5875d6c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29b5fd4e5875d6c2)]
    fn reference_29b5fd4e5875d6c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29b5fd4e5875d6c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d5cd2276b21b819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D5CD2276B21B819,
        GROUP_NAME,
        "count_javascript_s_5d5cd2276b21b819"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d5cd2276b21b819)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d5cd2276b21b819)]
    fn native_5d5cd2276b21b819(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d5cd2276b21b819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d5cd2276b21b819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5D5CD2276B21B819, GROUP_NAME, "count_rust_s_5d5cd2276b21b819")]
    #[bench::empty(args = (0usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d5cd2276b21b819)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d5cd2276b21b819)]
    fn rust_5d5cd2276b21b819(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d5cd2276b21b819"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d5cd2276b21b819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D5CD2276B21B819,
        GROUP_NAME,
        "count_rust_s_5d5cd2276b21b819"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d5cd2276b21b819)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d5cd2276b21b819)]
    fn reference_5d5cd2276b21b819(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d5cd2276b21b819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02444a7fafd7e8be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02444A7FAFD7E8BE,
        GROUP_NAME,
        "count_rust_pattern_02444a7fafd7e8be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02444a7fafd7e8be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02444a7fafd7e8be)]
    fn rust_02444a7fafd7e8be(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02444a7fafd7e8be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02444a7fafd7e8be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02444A7FAFD7E8BE,
        GROUP_NAME,
        "count_rust_pattern_02444a7fafd7e8be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02444a7fafd7e8be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02444a7fafd7e8be)]
    fn reference_02444a7fafd7e8be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02444a7fafd7e8be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33a4be203cca531e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33A4BE203CCA531E,
        GROUP_NAME,
        "count_javascript_w_33a4be203cca531e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33a4be203cca531e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33a4be203cca531e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33a4be203cca531e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33a4be203cca531e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33a4be203cca531e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33a4be203cca531e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33a4be203cca531e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33a4be203cca531e)]
    #[bench::space_run(args = (8usize), setup = setup_native_33a4be203cca531e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33a4be203cca531e)]
    #[bench::alternating(args = (10usize), setup = setup_native_33a4be203cca531e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33a4be203cca531e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33a4be203cca531e)]
    fn native_33a4be203cca531e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33a4be203cca531e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33a4be203cca531e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_33A4BE203CCA531E, GROUP_NAME, "count_rust_w_33a4be203cca531e")]
    #[bench::empty(args = (0usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33a4be203cca531e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33a4be203cca531e)]
    fn rust_33a4be203cca531e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33a4be203cca531e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33a4be203cca531e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33A4BE203CCA531E,
        GROUP_NAME,
        "count_rust_w_33a4be203cca531e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33a4be203cca531e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33a4be203cca531e)]
    fn reference_33a4be203cca531e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33a4be203cca531e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56145220503c28d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56145220503C28D2,
        GROUP_NAME,
        "count_javascript_s_56145220503c28d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56145220503c28d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56145220503c28d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56145220503c28d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56145220503c28d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56145220503c28d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56145220503c28d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56145220503c28d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56145220503c28d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_56145220503c28d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56145220503c28d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_56145220503c28d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56145220503c28d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56145220503c28d2)]
    fn native_56145220503c28d2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56145220503c28d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56145220503c28d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56145220503C28D2, GROUP_NAME, "count_rust_s_56145220503c28d2")]
    #[bench::empty(args = (0usize), setup = setup_rust_56145220503c28d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56145220503c28d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56145220503c28d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56145220503c28d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56145220503c28d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56145220503c28d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56145220503c28d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56145220503c28d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56145220503c28d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56145220503c28d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56145220503c28d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56145220503c28d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56145220503c28d2)]
    fn rust_56145220503c28d2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56145220503c28d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56145220503c28d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56145220503C28D2,
        GROUP_NAME,
        "count_rust_s_56145220503c28d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56145220503c28d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56145220503c28d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56145220503c28d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56145220503c28d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56145220503c28d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56145220503c28d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56145220503c28d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56145220503c28d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56145220503c28d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56145220503c28d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56145220503c28d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56145220503c28d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56145220503c28d2)]
    fn reference_56145220503c28d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56145220503c28d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4755e524086c8d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4755E524086C8D6,
        GROUP_NAME,
        "count_javascript_s_c4755e524086c8d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4755e524086c8d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4755e524086c8d6)]
    fn native_c4755e524086c8d6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4755e524086c8d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4755e524086c8d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C4755E524086C8D6, GROUP_NAME, "count_rust_s_c4755e524086c8d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4755e524086c8d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4755e524086c8d6)]
    fn rust_c4755e524086c8d6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4755e524086c8d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4755e524086c8d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4755E524086C8D6,
        GROUP_NAME,
        "count_rust_s_c4755e524086c8d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4755e524086c8d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4755e524086c8d6)]
    fn reference_c4755e524086c8d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4755e524086c8d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08d1910665d47bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08D1910665D47BF6,
        GROUP_NAME,
        "count_javascript_pattern_08d1910665d47bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08d1910665d47bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08d1910665d47bf6)]
    fn native_08d1910665d47bf6(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08d1910665d47bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08d1910665d47bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08D1910665D47BF6,
        GROUP_NAME,
        "count_rust_pattern_08d1910665d47bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08d1910665d47bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08d1910665d47bf6)]
    fn rust_08d1910665d47bf6(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08d1910665d47bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08d1910665d47bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08D1910665D47BF6,
        GROUP_NAME,
        "count_rust_pattern_08d1910665d47bf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08d1910665d47bf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08d1910665d47bf6)]
    fn reference_08d1910665d47bf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08d1910665d47bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b251d06b7bd85462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B251D06B7BD85462,
        GROUP_NAME,
        "count_javascript_s_pure_s_b251d06b7bd85462"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::space_run(args = (8usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::alternating(args = (10usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b251d06b7bd85462)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b251d06b7bd85462)]
    fn native_b251d06b7bd85462(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b251d06b7bd85462"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b251d06b7bd85462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B251D06B7BD85462,
        GROUP_NAME,
        "count_rust_s_pure_s_b251d06b7bd85462"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b251d06b7bd85462)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b251d06b7bd85462)]
    fn rust_b251d06b7bd85462(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b251d06b7bd85462"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b251d06b7bd85462(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B251D06B7BD85462,
        GROUP_NAME,
        "count_rust_s_pure_s_b251d06b7bd85462"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b251d06b7bd85462)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b251d06b7bd85462)]
    fn reference_b251d06b7bd85462(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b251d06b7bd85462"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c580229ab230ec40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C580229AB230EC40,
        GROUP_NAME,
        "count_javascript_s_no_side_effects_c580229ab230ec40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c580229ab230ec40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c580229ab230ec40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c580229ab230ec40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c580229ab230ec40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c580229ab230ec40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c580229ab230ec40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c580229ab230ec40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c580229ab230ec40)]
    #[bench::space_run(args = (8usize), setup = setup_native_c580229ab230ec40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c580229ab230ec40)]
    #[bench::alternating(args = (10usize), setup = setup_native_c580229ab230ec40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c580229ab230ec40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c580229ab230ec40)]
    fn native_c580229ab230ec40(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c580229ab230ec40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c580229ab230ec40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C580229AB230EC40,
        GROUP_NAME,
        "count_rust_s_no_side_effects_c580229ab230ec40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c580229ab230ec40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c580229ab230ec40)]
    fn rust_c580229ab230ec40(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c580229ab230ec40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c580229ab230ec40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C580229AB230EC40,
        GROUP_NAME,
        "count_rust_s_no_side_effects_c580229ab230ec40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c580229ab230ec40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c580229ab230ec40)]
    fn reference_c580229ab230ec40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c580229ab230ec40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61fd4172efaf504b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61FD4172EFAF504B,
        GROUP_NAME,
        "count_javascript_s_s_61fd4172efaf504b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::space_run(args = (8usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::alternating(args = (10usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61fd4172efaf504b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61fd4172efaf504b)]
    fn native_61fd4172efaf504b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61fd4172efaf504b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61fd4172efaf504b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_61FD4172EFAF504B, GROUP_NAME, "count_rust_s_s_61fd4172efaf504b")]
    #[bench::empty(args = (0usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61fd4172efaf504b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61fd4172efaf504b)]
    fn rust_61fd4172efaf504b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61fd4172efaf504b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61fd4172efaf504b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61FD4172EFAF504B,
        GROUP_NAME,
        "count_rust_s_s_61fd4172efaf504b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61fd4172efaf504b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61fd4172efaf504b)]
    fn reference_61fd4172efaf504b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61fd4172efaf504b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_550fcfba91e27baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_550FCFBA91E27BAF,
        GROUP_NAME,
        "count_javascript_w_w_s_550fcfba91e27baf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::space_run(args = (8usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::alternating(args = (10usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_550fcfba91e27baf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_550fcfba91e27baf)]
    fn native_550fcfba91e27baf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_550fcfba91e27baf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_550fcfba91e27baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_550FCFBA91E27BAF, GROUP_NAME, "count_rust_w_w_s_550fcfba91e27baf")]
    #[bench::empty(args = (0usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_550fcfba91e27baf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_550fcfba91e27baf)]
    fn rust_550fcfba91e27baf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_550fcfba91e27baf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_550fcfba91e27baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_550FCFBA91E27BAF,
        GROUP_NAME,
        "count_rust_w_w_s_550fcfba91e27baf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_550fcfba91e27baf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_550fcfba91e27baf)]
    fn reference_550fcfba91e27baf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_550fcfba91e27baf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80cf0de8565383c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80CF0DE8565383C2,
        GROUP_NAME,
        "count_javascript_s_80cf0de8565383c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80cf0de8565383c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80cf0de8565383c2)]
    fn native_80cf0de8565383c2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80cf0de8565383c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80cf0de8565383c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80CF0DE8565383C2, GROUP_NAME, "count_rust_s_80cf0de8565383c2")]
    #[bench::empty(args = (0usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80cf0de8565383c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80cf0de8565383c2)]
    fn rust_80cf0de8565383c2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80cf0de8565383c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80cf0de8565383c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80CF0DE8565383C2,
        GROUP_NAME,
        "count_rust_s_80cf0de8565383c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80cf0de8565383c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80cf0de8565383c2)]
    fn reference_80cf0de8565383c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80cf0de8565383c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_852a5e64c2d7370a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_852A5E64C2D7370A,
        GROUP_NAME,
        "count_javascript_w_s_852a5e64c2d7370a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::space_run(args = (8usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::alternating(args = (10usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_852a5e64c2d7370a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_852a5e64c2d7370a)]
    fn native_852a5e64c2d7370a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_852a5e64c2d7370a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_852a5e64c2d7370a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_852A5E64C2D7370A, GROUP_NAME, "count_rust_w_s_852a5e64c2d7370a")]
    #[bench::empty(args = (0usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_852a5e64c2d7370a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_852a5e64c2d7370a)]
    fn rust_852a5e64c2d7370a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_852a5e64c2d7370a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_852a5e64c2d7370a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_852A5E64C2D7370A,
        GROUP_NAME,
        "count_rust_w_s_852a5e64c2d7370a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_852a5e64c2d7370a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_852a5e64c2d7370a)]
    fn reference_852a5e64c2d7370a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_852a5e64c2d7370a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73eec062407494e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73EEC062407494E6,
        GROUP_NAME,
        "count_javascript_s_s_73eec062407494e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73eec062407494e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73eec062407494e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73eec062407494e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73eec062407494e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73eec062407494e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73eec062407494e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73eec062407494e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73eec062407494e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_73eec062407494e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73eec062407494e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_73eec062407494e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73eec062407494e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73eec062407494e6)]
    fn native_73eec062407494e6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73eec062407494e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73eec062407494e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_73EEC062407494E6, GROUP_NAME, "count_rust_s_s_73eec062407494e6")]
    #[bench::empty(args = (0usize), setup = setup_rust_73eec062407494e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73eec062407494e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73eec062407494e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73eec062407494e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73eec062407494e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73eec062407494e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73eec062407494e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73eec062407494e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73eec062407494e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73eec062407494e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73eec062407494e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73eec062407494e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73eec062407494e6)]
    fn rust_73eec062407494e6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73eec062407494e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73eec062407494e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73EEC062407494E6,
        GROUP_NAME,
        "count_rust_s_s_73eec062407494e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73eec062407494e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73eec062407494e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73eec062407494e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73eec062407494e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73eec062407494e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73eec062407494e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73eec062407494e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73eec062407494e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73eec062407494e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73eec062407494e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73eec062407494e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73eec062407494e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73eec062407494e6)]
    fn reference_73eec062407494e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73eec062407494e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ce6871c08e401b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CE6871C08E401B0,
        GROUP_NAME,
        "count_javascript_n_n_2ce6871c08e401b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ce6871c08e401b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ce6871c08e401b0)]
    fn native_2ce6871c08e401b0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ce6871c08e401b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ce6871c08e401b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CE6871C08E401B0, GROUP_NAME, "count_rust_n_n_2ce6871c08e401b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ce6871c08e401b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ce6871c08e401b0)]
    fn rust_2ce6871c08e401b0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ce6871c08e401b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ce6871c08e401b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CE6871C08E401B0,
        GROUP_NAME,
        "count_rust_n_n_2ce6871c08e401b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ce6871c08e401b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ce6871c08e401b0)]
    fn reference_2ce6871c08e401b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ce6871c08e401b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b0a1dc5bafb788c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B0A1DC5BAFB788C,
        GROUP_NAME,
        "count_javascript_s_s_5b0a1dc5bafb788c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b0a1dc5bafb788c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b0a1dc5bafb788c)]
    fn native_5b0a1dc5bafb788c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b0a1dc5bafb788c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b0a1dc5bafb788c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B0A1DC5BAFB788C, GROUP_NAME, "count_rust_s_s_5b0a1dc5bafb788c")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b0a1dc5bafb788c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b0a1dc5bafb788c)]
    fn rust_5b0a1dc5bafb788c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b0a1dc5bafb788c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b0a1dc5bafb788c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B0A1DC5BAFB788C,
        GROUP_NAME,
        "count_rust_s_s_5b0a1dc5bafb788c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b0a1dc5bafb788c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b0a1dc5bafb788c)]
    fn reference_5b0a1dc5bafb788c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b0a1dc5bafb788c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e0ca820ba37a1d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E0CA820BA37A1D2,
        GROUP_NAME,
        "count_javascript_s_n_n_2e0ca820ba37a1d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e0ca820ba37a1d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e0ca820ba37a1d2)]
    fn native_2e0ca820ba37a1d2(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e0ca820ba37a1d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e0ca820ba37a1d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E0CA820BA37A1D2, GROUP_NAME, "count_rust_s_n_n_2e0ca820ba37a1d2")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e0ca820ba37a1d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e0ca820ba37a1d2)]
    fn rust_2e0ca820ba37a1d2(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e0ca820ba37a1d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e0ca820ba37a1d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E0CA820BA37A1D2,
        GROUP_NAME,
        "count_rust_s_n_n_2e0ca820ba37a1d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e0ca820ba37a1d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e0ca820ba37a1d2)]
    fn reference_2e0ca820ba37a1d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e0ca820ba37a1d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47c676e942259b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47C676E942259B49,
        GROUP_NAME,
        "count_javascript_packages_47c676e942259b49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47c676e942259b49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47c676e942259b49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47c676e942259b49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47c676e942259b49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47c676e942259b49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47c676e942259b49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47c676e942259b49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47c676e942259b49)]
    #[bench::space_run(args = (8usize), setup = setup_native_47c676e942259b49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47c676e942259b49)]
    #[bench::alternating(args = (10usize), setup = setup_native_47c676e942259b49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47c676e942259b49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47c676e942259b49)]
    fn native_47c676e942259b49(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47c676e942259b49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47c676e942259b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47C676E942259B49,
        GROUP_NAME,
        "count_rust_packages_47c676e942259b49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47c676e942259b49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47c676e942259b49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47c676e942259b49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47c676e942259b49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47c676e942259b49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47c676e942259b49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47c676e942259b49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47c676e942259b49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47c676e942259b49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47c676e942259b49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47c676e942259b49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47c676e942259b49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47c676e942259b49)]
    fn rust_47c676e942259b49(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47c676e942259b49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47c676e942259b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47C676E942259B49,
        GROUP_NAME,
        "count_rust_packages_47c676e942259b49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47c676e942259b49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47c676e942259b49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47c676e942259b49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47c676e942259b49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47c676e942259b49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47c676e942259b49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47c676e942259b49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47c676e942259b49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47c676e942259b49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47c676e942259b49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47c676e942259b49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47c676e942259b49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47c676e942259b49)]
    fn reference_47c676e942259b49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47c676e942259b49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56144e20503c2206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56144E20503C2206,
        GROUP_NAME,
        "count_javascript_s_56144e20503c2206"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56144e20503c2206)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56144e20503c2206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56144e20503c2206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56144e20503c2206)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56144e20503c2206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56144e20503c2206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56144e20503c2206)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56144e20503c2206)]
    #[bench::space_run(args = (8usize), setup = setup_native_56144e20503c2206)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56144e20503c2206)]
    #[bench::alternating(args = (10usize), setup = setup_native_56144e20503c2206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56144e20503c2206)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56144e20503c2206)]
    fn native_56144e20503c2206(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56144e20503c2206"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56144e20503c2206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56144E20503C2206, GROUP_NAME, "count_rust_s_56144e20503c2206")]
    #[bench::empty(args = (0usize), setup = setup_rust_56144e20503c2206)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56144e20503c2206)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56144e20503c2206)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56144e20503c2206)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56144e20503c2206)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56144e20503c2206)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56144e20503c2206)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56144e20503c2206)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56144e20503c2206)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56144e20503c2206)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56144e20503c2206)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56144e20503c2206)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56144e20503c2206)]
    fn rust_56144e20503c2206(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56144e20503c2206"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56144e20503c2206(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56144E20503C2206,
        GROUP_NAME,
        "count_rust_s_56144e20503c2206"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56144e20503c2206)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56144e20503c2206)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56144e20503c2206)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56144e20503c2206)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56144e20503c2206)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56144e20503c2206)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56144e20503c2206)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56144e20503c2206)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56144e20503c2206)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56144e20503c2206)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56144e20503c2206)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56144e20503c2206)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56144e20503c2206)]
    fn reference_56144e20503c2206(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56144e20503c2206"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56146a20503c519a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56146A20503C519A,
        GROUP_NAME,
        "count_javascript_s_56146a20503c519a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56146a20503c519a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56146a20503c519a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56146a20503c519a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56146a20503c519a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56146a20503c519a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56146a20503c519a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56146a20503c519a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56146a20503c519a)]
    #[bench::space_run(args = (8usize), setup = setup_native_56146a20503c519a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56146a20503c519a)]
    #[bench::alternating(args = (10usize), setup = setup_native_56146a20503c519a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56146a20503c519a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56146a20503c519a)]
    fn native_56146a20503c519a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56146a20503c519a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56146a20503c519a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_56146A20503C519A, GROUP_NAME, "count_rust_s_56146a20503c519a")]
    #[bench::empty(args = (0usize), setup = setup_rust_56146a20503c519a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56146a20503c519a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56146a20503c519a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56146a20503c519a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56146a20503c519a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56146a20503c519a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56146a20503c519a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56146a20503c519a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56146a20503c519a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56146a20503c519a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56146a20503c519a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56146a20503c519a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56146a20503c519a)]
    fn rust_56146a20503c519a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56146a20503c519a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56146a20503c519a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56146A20503C519A,
        GROUP_NAME,
        "count_rust_s_56146a20503c519a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56146a20503c519a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56146a20503c519a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56146a20503c519a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56146a20503c519a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56146a20503c519a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56146a20503c519a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56146a20503c519a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56146a20503c519a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56146a20503c519a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56146a20503c519a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56146a20503c519a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56146a20503c519a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56146a20503c519a)]
    fn reference_56146a20503c519a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56146a20503c519a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f63c8df9406e2b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F63C8DF9406E2B9,
        GROUP_NAME,
        "count_javascript_zipfile_6f63c8df9406e2b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f63c8df9406e2b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f63c8df9406e2b9)]
    fn native_6f63c8df9406e2b9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f63c8df9406e2b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f63c8df9406e2b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F63C8DF9406E2B9,
        GROUP_NAME,
        "count_rust_zipfile_6f63c8df9406e2b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f63c8df9406e2b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f63c8df9406e2b9)]
    fn rust_6f63c8df9406e2b9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f63c8df9406e2b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f63c8df9406e2b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F63C8DF9406E2B9,
        GROUP_NAME,
        "count_rust_zipfile_6f63c8df9406e2b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f63c8df9406e2b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f63c8df9406e2b9)]
    fn reference_6f63c8df9406e2b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f63c8df9406e2b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fbb35e85568abb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FBB35E85568ABB3,
        GROUP_NAME,
        "count_javascript_s_7fbb35e85568abb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fbb35e85568abb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fbb35e85568abb3)]
    fn native_7fbb35e85568abb3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fbb35e85568abb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fbb35e85568abb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FBB35E85568ABB3, GROUP_NAME, "count_rust_s_7fbb35e85568abb3")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fbb35e85568abb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fbb35e85568abb3)]
    fn rust_7fbb35e85568abb3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fbb35e85568abb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fbb35e85568abb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FBB35E85568ABB3,
        GROUP_NAME,
        "count_rust_s_7fbb35e85568abb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fbb35e85568abb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fbb35e85568abb3)]
    fn reference_7fbb35e85568abb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fbb35e85568abb3"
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
                criterion::BenchmarkId::new(NATIVE_FAB423027D11CE73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fab423027d11ce73(regime);
                    bencher.iter(|| native_fab423027d11ce73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAB423027D11CE73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fab423027d11ce73(regime);
                    bencher.iter(|| rust_fab423027d11ce73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAB423027D11CE73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fab423027d11ce73(regime);
                    bencher.iter(|| reference_fab423027d11ce73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F71A84716CFEAC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f71a84716cfeac0(regime);
                    bencher.iter(|| native_6f71a84716cfeac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F71A84716CFEAC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f71a84716cfeac0(regime);
                    bencher.iter(|| rust_6f71a84716cfeac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F71A84716CFEAC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f71a84716cfeac0(regime);
                    bencher.iter(|| reference_6f71a84716cfeac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABB28DCAF3D1775D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abb28dcaf3d1775d(regime);
                    bencher.iter(|| native_abb28dcaf3d1775d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABB28DCAF3D1775D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abb28dcaf3d1775d(regime);
                    bencher.iter(|| rust_abb28dcaf3d1775d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABB28DCAF3D1775D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abb28dcaf3d1775d(regime);
                    bencher.iter(|| reference_abb28dcaf3d1775d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81E6589C608525AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81e6589c608525ab(regime);
                    bencher.iter(|| native_81e6589c608525ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81E6589C608525AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81e6589c608525ab(regime);
                    bencher.iter(|| rust_81e6589c608525ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81E6589C608525AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81e6589c608525ab(regime);
                    bencher.iter(|| reference_81e6589c608525ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69EF416774BDB6AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69ef416774bdb6ac(regime);
                    bencher.iter(|| native_69ef416774bdb6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69EF416774BDB6AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69ef416774bdb6ac(regime);
                    bencher.iter(|| rust_69ef416774bdb6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69EF416774BDB6AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69ef416774bdb6ac(regime);
                    bencher.iter(|| reference_69ef416774bdb6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E645DE25BB857D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e645de25bb857d20(regime);
                    bencher.iter(|| native_e645de25bb857d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E645DE25BB857D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e645de25bb857d20(regime);
                    bencher.iter(|| rust_e645de25bb857d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E645DE25BB857D20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e645de25bb857d20(regime);
                    bencher.iter(|| reference_e645de25bb857d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50CC5F823A3BFBF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50cc5f823a3bfbf8(regime);
                    bencher.iter(|| native_50cc5f823a3bfbf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50CC5F823A3BFBF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50cc5f823a3bfbf8(regime);
                    bencher.iter(|| rust_50cc5f823a3bfbf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50CC5F823A3BFBF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50cc5f823a3bfbf8(regime);
                    bencher.iter(|| reference_50cc5f823a3bfbf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABB21B41372A25D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abb21b41372a25d1(regime);
                    bencher.iter(|| native_abb21b41372a25d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABB21B41372A25D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abb21b41372a25d1(regime);
                    bencher.iter(|| rust_abb21b41372a25d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABB21B41372A25D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abb21b41372a25d1(regime);
                    bencher.iter(|| reference_abb21b41372a25d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60105B9F0C929697.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60105b9f0c929697(regime);
                    bencher.iter(|| native_60105b9f0c929697(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60105B9F0C929697.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60105b9f0c929697(regime);
                    bencher.iter(|| rust_60105b9f0c929697(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60105B9F0C929697.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60105b9f0c929697(regime);
                    bencher.iter(|| reference_60105b9f0c929697(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D0D193CE16DFE5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d0d193ce16dfe5d(regime);
                    bencher.iter(|| native_5d0d193ce16dfe5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D0D193CE16DFE5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d0d193ce16dfe5d(regime);
                    bencher.iter(|| rust_5d0d193ce16dfe5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D0D193CE16DFE5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d0d193ce16dfe5d(regime);
                    bencher.iter(|| reference_5d0d193ce16dfe5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29B5FD4E5875D6C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29b5fd4e5875d6c2(regime);
                    bencher.iter(|| native_29b5fd4e5875d6c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29B5FD4E5875D6C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29b5fd4e5875d6c2(regime);
                    bencher.iter(|| rust_29b5fd4e5875d6c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29B5FD4E5875D6C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29b5fd4e5875d6c2(regime);
                    bencher.iter(|| reference_29b5fd4e5875d6c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D5CD2276B21B819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d5cd2276b21b819(regime);
                    bencher.iter(|| native_5d5cd2276b21b819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D5CD2276B21B819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d5cd2276b21b819(regime);
                    bencher.iter(|| rust_5d5cd2276b21b819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D5CD2276B21B819.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d5cd2276b21b819(regime);
                    bencher.iter(|| reference_5d5cd2276b21b819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02444A7FAFD7E8BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02444a7fafd7e8be(regime);
                    bencher.iter(|| rust_02444a7fafd7e8be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02444A7FAFD7E8BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02444a7fafd7e8be(regime);
                    bencher.iter(|| reference_02444a7fafd7e8be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33A4BE203CCA531E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33a4be203cca531e(regime);
                    bencher.iter(|| native_33a4be203cca531e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33A4BE203CCA531E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33a4be203cca531e(regime);
                    bencher.iter(|| rust_33a4be203cca531e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33A4BE203CCA531E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33a4be203cca531e(regime);
                    bencher.iter(|| reference_33a4be203cca531e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56145220503C28D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56145220503c28d2(regime);
                    bencher.iter(|| native_56145220503c28d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56145220503C28D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56145220503c28d2(regime);
                    bencher.iter(|| rust_56145220503c28d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56145220503C28D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56145220503c28d2(regime);
                    bencher.iter(|| reference_56145220503c28d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4755E524086C8D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4755e524086c8d6(regime);
                    bencher.iter(|| native_c4755e524086c8d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4755E524086C8D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4755e524086c8d6(regime);
                    bencher.iter(|| rust_c4755e524086c8d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4755E524086C8D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4755e524086c8d6(regime);
                    bencher.iter(|| reference_c4755e524086c8d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08D1910665D47BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08d1910665d47bf6(regime);
                    bencher.iter(|| native_08d1910665d47bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08D1910665D47BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08d1910665d47bf6(regime);
                    bencher.iter(|| rust_08d1910665d47bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08D1910665D47BF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08d1910665d47bf6(regime);
                    bencher.iter(|| reference_08d1910665d47bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B251D06B7BD85462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b251d06b7bd85462(regime);
                    bencher.iter(|| native_b251d06b7bd85462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B251D06B7BD85462.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b251d06b7bd85462(regime);
                    bencher.iter(|| rust_b251d06b7bd85462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B251D06B7BD85462.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b251d06b7bd85462(regime);
                    bencher.iter(|| reference_b251d06b7bd85462(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C580229AB230EC40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c580229ab230ec40(regime);
                    bencher.iter(|| native_c580229ab230ec40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C580229AB230EC40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c580229ab230ec40(regime);
                    bencher.iter(|| rust_c580229ab230ec40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C580229AB230EC40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c580229ab230ec40(regime);
                    bencher.iter(|| reference_c580229ab230ec40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61FD4172EFAF504B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61fd4172efaf504b(regime);
                    bencher.iter(|| native_61fd4172efaf504b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61FD4172EFAF504B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61fd4172efaf504b(regime);
                    bencher.iter(|| rust_61fd4172efaf504b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61FD4172EFAF504B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61fd4172efaf504b(regime);
                    bencher.iter(|| reference_61fd4172efaf504b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_550FCFBA91E27BAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_550fcfba91e27baf(regime);
                    bencher.iter(|| native_550fcfba91e27baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_550FCFBA91E27BAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_550fcfba91e27baf(regime);
                    bencher.iter(|| rust_550fcfba91e27baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_550FCFBA91E27BAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_550fcfba91e27baf(regime);
                    bencher.iter(|| reference_550fcfba91e27baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80CF0DE8565383C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80cf0de8565383c2(regime);
                    bencher.iter(|| native_80cf0de8565383c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80CF0DE8565383C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80cf0de8565383c2(regime);
                    bencher.iter(|| rust_80cf0de8565383c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80CF0DE8565383C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80cf0de8565383c2(regime);
                    bencher.iter(|| reference_80cf0de8565383c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_852A5E64C2D7370A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_852a5e64c2d7370a(regime);
                    bencher.iter(|| native_852a5e64c2d7370a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_852A5E64C2D7370A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_852a5e64c2d7370a(regime);
                    bencher.iter(|| rust_852a5e64c2d7370a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_852A5E64C2D7370A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_852a5e64c2d7370a(regime);
                    bencher.iter(|| reference_852a5e64c2d7370a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73EEC062407494E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73eec062407494e6(regime);
                    bencher.iter(|| native_73eec062407494e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73EEC062407494E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73eec062407494e6(regime);
                    bencher.iter(|| rust_73eec062407494e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73EEC062407494E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73eec062407494e6(regime);
                    bencher.iter(|| reference_73eec062407494e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CE6871C08E401B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ce6871c08e401b0(regime);
                    bencher.iter(|| native_2ce6871c08e401b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CE6871C08E401B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ce6871c08e401b0(regime);
                    bencher.iter(|| rust_2ce6871c08e401b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CE6871C08E401B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ce6871c08e401b0(regime);
                    bencher.iter(|| reference_2ce6871c08e401b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B0A1DC5BAFB788C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b0a1dc5bafb788c(regime);
                    bencher.iter(|| native_5b0a1dc5bafb788c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B0A1DC5BAFB788C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b0a1dc5bafb788c(regime);
                    bencher.iter(|| rust_5b0a1dc5bafb788c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B0A1DC5BAFB788C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b0a1dc5bafb788c(regime);
                    bencher.iter(|| reference_5b0a1dc5bafb788c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E0CA820BA37A1D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e0ca820ba37a1d2(regime);
                    bencher.iter(|| native_2e0ca820ba37a1d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E0CA820BA37A1D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e0ca820ba37a1d2(regime);
                    bencher.iter(|| rust_2e0ca820ba37a1d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E0CA820BA37A1D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e0ca820ba37a1d2(regime);
                    bencher.iter(|| reference_2e0ca820ba37a1d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47C676E942259B49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47c676e942259b49(regime);
                    bencher.iter(|| native_47c676e942259b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47C676E942259B49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47c676e942259b49(regime);
                    bencher.iter(|| rust_47c676e942259b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47C676E942259B49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47c676e942259b49(regime);
                    bencher.iter(|| reference_47c676e942259b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56144E20503C2206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56144e20503c2206(regime);
                    bencher.iter(|| native_56144e20503c2206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56144E20503C2206.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56144e20503c2206(regime);
                    bencher.iter(|| rust_56144e20503c2206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56144E20503C2206.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56144e20503c2206(regime);
                    bencher.iter(|| reference_56144e20503c2206(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56146A20503C519A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56146a20503c519a(regime);
                    bencher.iter(|| native_56146a20503c519a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56146A20503C519A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56146a20503c519a(regime);
                    bencher.iter(|| rust_56146a20503c519a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56146A20503C519A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56146a20503c519a(regime);
                    bencher.iter(|| reference_56146a20503c519a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F63C8DF9406E2B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f63c8df9406e2b9(regime);
                    bencher.iter(|| native_6f63c8df9406e2b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F63C8DF9406E2B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f63c8df9406e2b9(regime);
                    bencher.iter(|| rust_6f63c8df9406e2b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F63C8DF9406E2B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f63c8df9406e2b9(regime);
                    bencher.iter(|| reference_6f63c8df9406e2b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FBB35E85568ABB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fbb35e85568abb3(regime);
                    bencher.iter(|| native_7fbb35e85568abb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FBB35E85568ABB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fbb35e85568abb3(regime);
                    bencher.iter(|| rust_7fbb35e85568abb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FBB35E85568ABB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fbb35e85568abb3(regime);
                    bencher.iter(|| reference_7fbb35e85568abb3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FAB423027D11CE73 , RUST_FAB423027D11CE73 , REFERENCE_FAB423027D11CE73 , NATIVE_6F71A84716CFEAC0 , RUST_6F71A84716CFEAC0 , REFERENCE_6F71A84716CFEAC0 , NATIVE_ABB28DCAF3D1775D , RUST_ABB28DCAF3D1775D , REFERENCE_ABB28DCAF3D1775D , NATIVE_81E6589C608525AB , RUST_81E6589C608525AB , REFERENCE_81E6589C608525AB , NATIVE_69EF416774BDB6AC , RUST_69EF416774BDB6AC , REFERENCE_69EF416774BDB6AC , NATIVE_E645DE25BB857D20 , RUST_E645DE25BB857D20 , REFERENCE_E645DE25BB857D20 , NATIVE_50CC5F823A3BFBF8 , RUST_50CC5F823A3BFBF8 , REFERENCE_50CC5F823A3BFBF8 , NATIVE_ABB21B41372A25D1 , RUST_ABB21B41372A25D1 , REFERENCE_ABB21B41372A25D1 , NATIVE_60105B9F0C929697 , RUST_60105B9F0C929697 , REFERENCE_60105B9F0C929697 , NATIVE_5D0D193CE16DFE5D , RUST_5D0D193CE16DFE5D , REFERENCE_5D0D193CE16DFE5D , NATIVE_29B5FD4E5875D6C2 , RUST_29B5FD4E5875D6C2 , REFERENCE_29B5FD4E5875D6C2 , NATIVE_5D5CD2276B21B819 , RUST_5D5CD2276B21B819 , REFERENCE_5D5CD2276B21B819 , RUST_02444A7FAFD7E8BE , REFERENCE_02444A7FAFD7E8BE , NATIVE_33A4BE203CCA531E , RUST_33A4BE203CCA531E , REFERENCE_33A4BE203CCA531E , NATIVE_56145220503C28D2 , RUST_56145220503C28D2 , REFERENCE_56145220503C28D2 , NATIVE_C4755E524086C8D6 , RUST_C4755E524086C8D6 , REFERENCE_C4755E524086C8D6 , NATIVE_08D1910665D47BF6 , RUST_08D1910665D47BF6 , REFERENCE_08D1910665D47BF6 , NATIVE_B251D06B7BD85462 , RUST_B251D06B7BD85462 , REFERENCE_B251D06B7BD85462 , NATIVE_C580229AB230EC40 , RUST_C580229AB230EC40 , REFERENCE_C580229AB230EC40 , NATIVE_61FD4172EFAF504B , RUST_61FD4172EFAF504B , REFERENCE_61FD4172EFAF504B , NATIVE_550FCFBA91E27BAF , RUST_550FCFBA91E27BAF , REFERENCE_550FCFBA91E27BAF , NATIVE_80CF0DE8565383C2 , RUST_80CF0DE8565383C2 , REFERENCE_80CF0DE8565383C2 , NATIVE_852A5E64C2D7370A , RUST_852A5E64C2D7370A , REFERENCE_852A5E64C2D7370A , NATIVE_73EEC062407494E6 , RUST_73EEC062407494E6 , REFERENCE_73EEC062407494E6 , NATIVE_2CE6871C08E401B0 , RUST_2CE6871C08E401B0 , REFERENCE_2CE6871C08E401B0 , NATIVE_5B0A1DC5BAFB788C , RUST_5B0A1DC5BAFB788C , REFERENCE_5B0A1DC5BAFB788C , NATIVE_2E0CA820BA37A1D2 , RUST_2E0CA820BA37A1D2 , REFERENCE_2E0CA820BA37A1D2 , NATIVE_47C676E942259B49 , RUST_47C676E942259B49 , REFERENCE_47C676E942259B49 , NATIVE_56144E20503C2206 , RUST_56144E20503C2206 , REFERENCE_56144E20503C2206 , NATIVE_56146A20503C519A , RUST_56146A20503C519A , REFERENCE_56146A20503C519A , NATIVE_6F63C8DF9406E2B9 , RUST_6F63C8DF9406E2B9 , REFERENCE_6F63C8DF9406E2B9 , NATIVE_7FBB35E85568ABB3 , RUST_7FBB35E85568ABB3 , REFERENCE_7FBB35E85568ABB3] , } , } ,);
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
