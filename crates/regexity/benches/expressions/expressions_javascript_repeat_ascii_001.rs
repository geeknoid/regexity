//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_001";
regexity::regex!(Native0, "<([a-z-]+)\\(\\)>", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "<([a-z-]+)\\(\\)>", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "<link rel=\"stylesheet\" href=\"([a-zA-Z0-9/_.?=%-]+)\"",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "<link rel=\"stylesheet\" href=\"([a-zA-Z0-9/_.?=%-]+)\"",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "%([0-9A-F]{2})", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "%([0-9A-F]{2})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "at ([a-zA-Z0-9_.]*)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "at ([a-zA-Z0-9_.]*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<[a-z-]+>", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<[a-z-]+>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Line [0-9]+: ", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Line [0-9]+: ", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "sass-embedded-[a-z0-9]+-[a-z0-9]+",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "sass-embedded-[a-z0-9]+-[a-z0-9]+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\n +", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\n +", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "%[0-9a-f]{2}", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "%[0-9a-f]{2}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "<[a-z-]*selector[a-z-]*>", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "<[a-z-]*selector[a-z-]*>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "; *", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "; *", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, ", *", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, ", *", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\\\(\\\\)?", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\\\(\\\\)?", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "first(\\(\\))?", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "first(\\(\\))?", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "last(\\(\\))?", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "last(\\(\\))?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "contentframe(\\(\\))?", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "contentframe(\\(\\))?", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "pierceframes(\\(\\))?", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "pierceframes(\\(\\))?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\[abs(olute)?-?resource-?path\\]",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\[abs(olute)?-?resource-?path\\]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\r\\n?", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\r\\n?", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "https:?", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "https:?", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\[all-?loaders\\]\\[resource\\]",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\[all-?loaders\\]\\[resource\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[resource-?path\\]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[resource-?path\\]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "filter\\(,?visible=true\\)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "filter\\(,?visible=true\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\[all-?loaders\\]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\[all-?loaders\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "<\\/?em>", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "<\\/?em>", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "filter\\(,?visible=false\\)",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "filter\\(,?visible=false\\)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(-\\*){2,}", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(-\\*){2,}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(\\/node_modules)+", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(\\/node_modules)+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?:\\\\[nr])+", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?:\\\\[nr])+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[a-z]+", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[a-z]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[\\\\/:*?\"<>|]+", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[\\\\/:*?\"<>|]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[a-z_0-9]+", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[a-z_0-9]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4258usize,
        id: "ccab4feeaaa7bd63",
        pattern: "<([a-z-]+)\\(\\)>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 4412usize,
        id: "e9decf400f66a27d",
        pattern: "<link rel=\"stylesheet\" href=\"([a-zA-Z0-9/_.?=%-]+)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/integrations/utils.ts",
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
        index: 357usize,
        id: "8ec3c9f521430409",
        pattern: "%([0-9A-F]{2})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/fetch.js",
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
        index: 13084usize,
        id: "82635f34c76bc052",
        pattern: "at ([a-zA-Z0-9_.]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/AbstractMethodError.js",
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
        index: 4312usize,
        id: "20fdf9545de14083",
        pattern: "<[a-z-]+>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 4936usize,
        id: "b540b58c9c8328be",
        pattern: "Line [0-9]+: ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Script.js",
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
        index: 13718usize,
        id: "4e4e461be652547c",
        pattern: "sass-embedded-[a-z0-9]+-[a-z0-9]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 8059usize,
        id: "d768003da15c0b42",
        pattern: "\\n +",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/definition.js",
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
        index: 395usize,
        id: "6d233717eee0bfa2",
        pattern: "%[0-9a-f]{2}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 4311usize,
        id: "2c608fe83c0e6b3c",
        pattern: "<[a-z-]*selector[a-z-]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 3750usize,
        id: "9c3dcb18495a8c8c",
        pattern: "; *",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/har/harTracer.ts",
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
        index: 3264usize,
        id: "e7308817e30c0181",
        pattern: ", *",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 7495usize,
        id: "21a0aaeceb26d1ff",
        pattern: "\\\\(\\\\)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 13291usize,
        id: "2502bcea996d9eb4",
        pattern: "first(\\(\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13505usize,
        id: "9fb1b628b7cacf0c",
        pattern: "last(\\(\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13166usize,
        id: "d8a55f1352feeb4e",
        pattern: "contentframe(\\(\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13639usize,
        id: "ff675935500aa7ea",
        pattern: "pierceframes(\\(\\))?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7430usize,
        id: "b1993e51e24bd4f5",
        pattern: "\\[abs(olute)?-?resource-?path\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 8135usize,
        id: "08e069538776a9ba",
        pattern: "\\r\\n?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 13408usize,
        id: "f5f6b80968d15c15",
        pattern: "https:?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/http.js",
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
        index: 7432usize,
        id: "00ba7d817683bad4",
        pattern: "\\[all-?loaders\\]\\[resource\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 7457usize,
        id: "5efc0e93b38a1318",
        pattern: "\\[resource-?path\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 13286usize,
        id: "75f92110d272e894",
        pattern: "filter\\(,?visible=true\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7431usize,
        id: "cc136b6385a752fa",
        pattern: "\\[all-?loaders\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ModuleFilenameHelpers.js",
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
        index: 4324usize,
        id: "e6884d21d3525279",
        pattern: "<\\/?em>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/main/build-site.js",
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
        index: 13285usize,
        id: "fc44b5dd6557ebd5",
        pattern: "filter\\(,?visible=false\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 626usize,
        id: "e65d95cfea8c9425",
        pattern: "(-\\*){2,}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utilities.ts",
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
        index: 2637usize,
        id: "e6e4296411b03dac",
        pattern: "(\\/node_modules)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/edit.js",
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
        index: 994usize,
        id: "dfaffdfab9b6af8e",
        pattern: "(?:\\\\[nr])+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 6197usize,
        id: "0079c02eba69918a",
        pattern: "[a-z]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/misc.js",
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
        index: 5656usize,
        id: "387dcc45204302a0",
        pattern: "[\\\\/:*?\"<>|]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/patching/commands/src/getEditDirPath.ts",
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
        index: 6207usize,
        id: "5a6655689a36b38b",
        pattern: "[a-z_0-9]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/parsers/GLSLNodeFunction.js",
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
    fn setup_rust_ccab4feeaaa7bd63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CCAB4FEEAAA7BD63, GROUP_NAME, "count_rust_a_z_ccab4feeaaa7bd63")]
    #[bench::empty(args = (0usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccab4feeaaa7bd63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccab4feeaaa7bd63)]
    fn rust_ccab4feeaaa7bd63(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccab4feeaaa7bd63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccab4feeaaa7bd63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCAB4FEEAAA7BD63,
        GROUP_NAME,
        "count_rust_a_z_ccab4feeaaa7bd63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccab4feeaaa7bd63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccab4feeaaa7bd63)]
    fn reference_ccab4feeaaa7bd63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccab4feeaaa7bd63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9decf400f66a27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9DECF400F66A27D,
        GROUP_NAME,
        "count_rust_link_rel_stylesheet_href_e9decf400f66a27d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9decf400f66a27d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9decf400f66a27d)]
    fn rust_e9decf400f66a27d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9decf400f66a27d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9decf400f66a27d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9DECF400F66A27D,
        GROUP_NAME,
        "count_rust_link_rel_stylesheet_href_e9decf400f66a27d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9decf400f66a27d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9decf400f66a27d)]
    fn reference_e9decf400f66a27d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9decf400f66a27d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ec3c9f521430409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EC3C9F521430409,
        GROUP_NAME,
        "count_rust_0_9a_f_2_8ec3c9f521430409"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ec3c9f521430409)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ec3c9f521430409)]
    fn rust_8ec3c9f521430409(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ec3c9f521430409"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ec3c9f521430409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EC3C9F521430409,
        GROUP_NAME,
        "count_rust_0_9a_f_2_8ec3c9f521430409"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ec3c9f521430409)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ec3c9f521430409)]
    fn reference_8ec3c9f521430409(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ec3c9f521430409"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82635f34c76bc052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82635F34C76BC052,
        GROUP_NAME,
        "count_rust_at_a_za_z0_82635f34c76bc052"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82635f34c76bc052)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82635f34c76bc052)]
    fn rust_82635f34c76bc052(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82635f34c76bc052"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82635f34c76bc052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82635F34C76BC052,
        GROUP_NAME,
        "count_rust_at_a_za_z0_82635f34c76bc052"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82635f34c76bc052)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82635f34c76bc052)]
    fn reference_82635f34c76bc052(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82635f34c76bc052"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20fdf9545de14083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_20FDF9545DE14083, GROUP_NAME, "count_rust_a_z_20fdf9545de14083")]
    #[bench::empty(args = (0usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20fdf9545de14083)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20fdf9545de14083)]
    fn rust_20fdf9545de14083(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20fdf9545de14083"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20fdf9545de14083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20FDF9545DE14083,
        GROUP_NAME,
        "count_rust_a_z_20fdf9545de14083"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20fdf9545de14083)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20fdf9545de14083)]
    fn reference_20fdf9545de14083(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20fdf9545de14083"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b540b58c9c8328be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B540B58C9C8328BE,
        GROUP_NAME,
        "count_rust_line_0_9_b540b58c9c8328be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b540b58c9c8328be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b540b58c9c8328be)]
    fn rust_b540b58c9c8328be(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b540b58c9c8328be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b540b58c9c8328be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B540B58C9C8328BE,
        GROUP_NAME,
        "count_rust_line_0_9_b540b58c9c8328be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b540b58c9c8328be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b540b58c9c8328be)]
    fn reference_b540b58c9c8328be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b540b58c9c8328be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e4e461be652547c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E4E461BE652547C,
        GROUP_NAME,
        "count_rust_sass_embedded_a_z0_4e4e461be652547c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e4e461be652547c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e4e461be652547c)]
    fn rust_4e4e461be652547c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e4e461be652547c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e4e461be652547c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E4E461BE652547C,
        GROUP_NAME,
        "count_rust_sass_embedded_a_z0_4e4e461be652547c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e4e461be652547c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e4e461be652547c)]
    fn reference_4e4e461be652547c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e4e461be652547c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d768003da15c0b42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D768003DA15C0B42, GROUP_NAME, "count_rust_n_d768003da15c0b42")]
    #[bench::empty(args = (0usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d768003da15c0b42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d768003da15c0b42)]
    fn rust_d768003da15c0b42(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d768003da15c0b42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d768003da15c0b42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D768003DA15C0B42,
        GROUP_NAME,
        "count_rust_n_d768003da15c0b42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d768003da15c0b42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d768003da15c0b42)]
    fn reference_d768003da15c0b42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d768003da15c0b42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d233717eee0bfa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D233717EEE0BFA2,
        GROUP_NAME,
        "count_rust_0_9a_f_2_6d233717eee0bfa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d233717eee0bfa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d233717eee0bfa2)]
    fn rust_6d233717eee0bfa2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d233717eee0bfa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d233717eee0bfa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D233717EEE0BFA2,
        GROUP_NAME,
        "count_rust_0_9a_f_2_6d233717eee0bfa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d233717eee0bfa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d233717eee0bfa2)]
    fn reference_6d233717eee0bfa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d233717eee0bfa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c608fe83c0e6b3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C608FE83C0E6B3C,
        GROUP_NAME,
        "count_rust_a_z_selector_a_2c608fe83c0e6b3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c608fe83c0e6b3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c608fe83c0e6b3c)]
    fn rust_2c608fe83c0e6b3c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c608fe83c0e6b3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c608fe83c0e6b3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C608FE83C0E6B3C,
        GROUP_NAME,
        "count_rust_a_z_selector_a_2c608fe83c0e6b3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c608fe83c0e6b3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c608fe83c0e6b3c)]
    fn reference_2c608fe83c0e6b3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c608fe83c0e6b3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c3dcb18495a8c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C3DCB18495A8C8C,
        GROUP_NAME,
        "count_rust_pattern_9c3dcb18495a8c8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c3dcb18495a8c8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c3dcb18495a8c8c)]
    fn rust_9c3dcb18495a8c8c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c3dcb18495a8c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c3dcb18495a8c8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C3DCB18495A8C8C,
        GROUP_NAME,
        "count_rust_pattern_9c3dcb18495a8c8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c3dcb18495a8c8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c3dcb18495a8c8c)]
    fn reference_9c3dcb18495a8c8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c3dcb18495a8c8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7308817e30c0181(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7308817E30C0181,
        GROUP_NAME,
        "count_rust_pattern_e7308817e30c0181"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7308817e30c0181)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7308817e30c0181)]
    fn rust_e7308817e30c0181(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7308817e30c0181"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7308817e30c0181(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7308817E30C0181,
        GROUP_NAME,
        "count_rust_pattern_e7308817e30c0181"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7308817e30c0181)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7308817e30c0181)]
    fn reference_e7308817e30c0181(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7308817e30c0181"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21a0aaeceb26d1ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21A0AAECEB26D1FF,
        GROUP_NAME,
        "count_rust_pattern_21a0aaeceb26d1ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21a0aaeceb26d1ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21a0aaeceb26d1ff)]
    fn rust_21a0aaeceb26d1ff(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21a0aaeceb26d1ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21a0aaeceb26d1ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21A0AAECEB26D1FF,
        GROUP_NAME,
        "count_rust_pattern_21a0aaeceb26d1ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21a0aaeceb26d1ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21a0aaeceb26d1ff)]
    fn reference_21a0aaeceb26d1ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21a0aaeceb26d1ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2502bcea996d9eb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2502BCEA996D9EB4, GROUP_NAME, "count_rust_first_2502bcea996d9eb4")]
    #[bench::empty(args = (0usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2502bcea996d9eb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2502bcea996d9eb4)]
    fn rust_2502bcea996d9eb4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2502bcea996d9eb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2502bcea996d9eb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2502BCEA996D9EB4,
        GROUP_NAME,
        "count_rust_first_2502bcea996d9eb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2502bcea996d9eb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2502bcea996d9eb4)]
    fn reference_2502bcea996d9eb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2502bcea996d9eb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fb1b628b7cacf0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9FB1B628B7CACF0C, GROUP_NAME, "count_rust_last_9fb1b628b7cacf0c")]
    #[bench::empty(args = (0usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fb1b628b7cacf0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fb1b628b7cacf0c)]
    fn rust_9fb1b628b7cacf0c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fb1b628b7cacf0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fb1b628b7cacf0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FB1B628B7CACF0C,
        GROUP_NAME,
        "count_rust_last_9fb1b628b7cacf0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fb1b628b7cacf0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fb1b628b7cacf0c)]
    fn reference_9fb1b628b7cacf0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fb1b628b7cacf0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8a55f1352feeb4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8A55F1352FEEB4E,
        GROUP_NAME,
        "count_rust_contentframe_d8a55f1352feeb4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8a55f1352feeb4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8a55f1352feeb4e)]
    fn rust_d8a55f1352feeb4e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8a55f1352feeb4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8a55f1352feeb4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8A55F1352FEEB4E,
        GROUP_NAME,
        "count_rust_contentframe_d8a55f1352feeb4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8a55f1352feeb4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8a55f1352feeb4e)]
    fn reference_d8a55f1352feeb4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8a55f1352feeb4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff675935500aa7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF675935500AA7EA,
        GROUP_NAME,
        "count_rust_pierceframes_ff675935500aa7ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff675935500aa7ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff675935500aa7ea)]
    fn rust_ff675935500aa7ea(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff675935500aa7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff675935500aa7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF675935500AA7EA,
        GROUP_NAME,
        "count_rust_pierceframes_ff675935500aa7ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff675935500aa7ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff675935500aa7ea)]
    fn reference_ff675935500aa7ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff675935500aa7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1993e51e24bd4f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1993E51E24BD4F5,
        GROUP_NAME,
        "count_rust_abs_olute_resource_path_b1993e51e24bd4f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1993e51e24bd4f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1993e51e24bd4f5)]
    fn rust_b1993e51e24bd4f5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1993e51e24bd4f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1993e51e24bd4f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1993E51E24BD4F5,
        GROUP_NAME,
        "count_rust_abs_olute_resource_path_b1993e51e24bd4f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1993e51e24bd4f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1993e51e24bd4f5)]
    fn reference_b1993e51e24bd4f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1993e51e24bd4f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08e069538776a9ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_08E069538776A9BA, GROUP_NAME, "count_rust_r_n_08e069538776a9ba")]
    #[bench::empty(args = (0usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08e069538776a9ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08e069538776a9ba)]
    fn rust_08e069538776a9ba(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08e069538776a9ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08e069538776a9ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08E069538776A9BA,
        GROUP_NAME,
        "count_rust_r_n_08e069538776a9ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08e069538776a9ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08e069538776a9ba)]
    fn reference_08e069538776a9ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08e069538776a9ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5f6b80968d15c15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F5F6B80968D15C15, GROUP_NAME, "count_rust_https_f5f6b80968d15c15")]
    #[bench::empty(args = (0usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5f6b80968d15c15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5f6b80968d15c15)]
    fn rust_f5f6b80968d15c15(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5f6b80968d15c15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5f6b80968d15c15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5F6B80968D15C15,
        GROUP_NAME,
        "count_rust_https_f5f6b80968d15c15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5f6b80968d15c15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5f6b80968d15c15)]
    fn reference_f5f6b80968d15c15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5f6b80968d15c15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00ba7d817683bad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00BA7D817683BAD4,
        GROUP_NAME,
        "count_rust_all_loaders_resource_00ba7d817683bad4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00ba7d817683bad4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00ba7d817683bad4)]
    fn rust_00ba7d817683bad4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00ba7d817683bad4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00ba7d817683bad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00BA7D817683BAD4,
        GROUP_NAME,
        "count_rust_all_loaders_resource_00ba7d817683bad4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00ba7d817683bad4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00ba7d817683bad4)]
    fn reference_00ba7d817683bad4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00ba7d817683bad4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5efc0e93b38a1318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EFC0E93B38A1318,
        GROUP_NAME,
        "count_rust_resource_path_5efc0e93b38a1318"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5efc0e93b38a1318)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5efc0e93b38a1318)]
    fn rust_5efc0e93b38a1318(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5efc0e93b38a1318"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5efc0e93b38a1318(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EFC0E93B38A1318,
        GROUP_NAME,
        "count_rust_resource_path_5efc0e93b38a1318"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5efc0e93b38a1318)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5efc0e93b38a1318)]
    fn reference_5efc0e93b38a1318(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5efc0e93b38a1318"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75f92110d272e894(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75F92110D272E894,
        GROUP_NAME,
        "count_rust_filter_visible_true_75f92110d272e894"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75f92110d272e894)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75f92110d272e894)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75f92110d272e894)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75f92110d272e894)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75f92110d272e894)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75f92110d272e894)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75f92110d272e894)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75f92110d272e894)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75f92110d272e894)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75f92110d272e894)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75f92110d272e894)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75f92110d272e894)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75f92110d272e894)]
    fn rust_75f92110d272e894(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75f92110d272e894"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75f92110d272e894(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75F92110D272E894,
        GROUP_NAME,
        "count_rust_filter_visible_true_75f92110d272e894"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75f92110d272e894)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75f92110d272e894)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75f92110d272e894)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75f92110d272e894)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75f92110d272e894)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75f92110d272e894)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75f92110d272e894)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75f92110d272e894)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75f92110d272e894)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75f92110d272e894)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75f92110d272e894)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75f92110d272e894)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75f92110d272e894)]
    fn reference_75f92110d272e894(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75f92110d272e894"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc136b6385a752fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC136B6385A752FA,
        GROUP_NAME,
        "count_rust_all_loaders_cc136b6385a752fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc136b6385a752fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc136b6385a752fa)]
    fn rust_cc136b6385a752fa(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc136b6385a752fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc136b6385a752fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC136B6385A752FA,
        GROUP_NAME,
        "count_rust_all_loaders_cc136b6385a752fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc136b6385a752fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc136b6385a752fa)]
    fn reference_cc136b6385a752fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc136b6385a752fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6884d21d3525279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E6884D21D3525279, GROUP_NAME, "count_rust_em_e6884d21d3525279")]
    #[bench::empty(args = (0usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6884d21d3525279)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6884d21d3525279)]
    fn rust_e6884d21d3525279(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6884d21d3525279"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6884d21d3525279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6884D21D3525279,
        GROUP_NAME,
        "count_rust_em_e6884d21d3525279"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6884d21d3525279)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6884d21d3525279)]
    fn reference_e6884d21d3525279(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6884d21d3525279"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc44b5dd6557ebd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC44B5DD6557EBD5,
        GROUP_NAME,
        "count_rust_filter_visible_false_fc44b5dd6557ebd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc44b5dd6557ebd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc44b5dd6557ebd5)]
    fn rust_fc44b5dd6557ebd5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc44b5dd6557ebd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc44b5dd6557ebd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC44B5DD6557EBD5,
        GROUP_NAME,
        "count_rust_filter_visible_false_fc44b5dd6557ebd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc44b5dd6557ebd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc44b5dd6557ebd5)]
    fn reference_fc44b5dd6557ebd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc44b5dd6557ebd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e65d95cfea8c9425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E65D95CFEA8C9425, GROUP_NAME, "count_rust_2_e65d95cfea8c9425")]
    #[bench::empty(args = (0usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e65d95cfea8c9425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e65d95cfea8c9425)]
    fn rust_e65d95cfea8c9425(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e65d95cfea8c9425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e65d95cfea8c9425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E65D95CFEA8C9425,
        GROUP_NAME,
        "count_rust_2_e65d95cfea8c9425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e65d95cfea8c9425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e65d95cfea8c9425)]
    fn reference_e65d95cfea8c9425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e65d95cfea8c9425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6e4296411b03dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6E4296411B03DAC,
        GROUP_NAME,
        "count_rust_node_modules_e6e4296411b03dac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6e4296411b03dac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6e4296411b03dac)]
    fn rust_e6e4296411b03dac(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6e4296411b03dac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6e4296411b03dac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6E4296411B03DAC,
        GROUP_NAME,
        "count_rust_node_modules_e6e4296411b03dac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6e4296411b03dac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6e4296411b03dac)]
    fn reference_e6e4296411b03dac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6e4296411b03dac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfaffdfab9b6af8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DFAFFDFAB9B6AF8E, GROUP_NAME, "count_rust_nr_dfaffdfab9b6af8e")]
    #[bench::empty(args = (0usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfaffdfab9b6af8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfaffdfab9b6af8e)]
    fn rust_dfaffdfab9b6af8e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfaffdfab9b6af8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfaffdfab9b6af8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFAFFDFAB9B6AF8E,
        GROUP_NAME,
        "count_rust_nr_dfaffdfab9b6af8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfaffdfab9b6af8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfaffdfab9b6af8e)]
    fn reference_dfaffdfab9b6af8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfaffdfab9b6af8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0079c02eba69918a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0079C02EBA69918A, GROUP_NAME, "count_rust_a_z_0079c02eba69918a")]
    #[bench::empty(args = (0usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0079c02eba69918a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0079c02eba69918a)]
    fn rust_0079c02eba69918a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0079c02eba69918a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0079c02eba69918a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0079C02EBA69918A,
        GROUP_NAME,
        "count_rust_a_z_0079c02eba69918a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0079c02eba69918a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0079c02eba69918a)]
    fn reference_0079c02eba69918a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0079c02eba69918a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_387dcc45204302a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_387DCC45204302A0,
        GROUP_NAME,
        "count_rust_pattern_387dcc45204302a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_387dcc45204302a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_387dcc45204302a0)]
    fn rust_387dcc45204302a0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_387dcc45204302a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_387dcc45204302a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_387DCC45204302A0,
        GROUP_NAME,
        "count_rust_pattern_387dcc45204302a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_387dcc45204302a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_387dcc45204302a0)]
    fn reference_387dcc45204302a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_387dcc45204302a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a6655689a36b38b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A6655689A36B38B,
        GROUP_NAME,
        "count_rust_a_z_0_9_5a6655689a36b38b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a6655689a36b38b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a6655689a36b38b)]
    fn rust_5a6655689a36b38b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a6655689a36b38b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a6655689a36b38b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A6655689A36B38B,
        GROUP_NAME,
        "count_rust_a_z_0_9_5a6655689a36b38b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a6655689a36b38b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a6655689a36b38b)]
    fn reference_5a6655689a36b38b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a6655689a36b38b"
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
                criterion::BenchmarkId::new(RUST_CCAB4FEEAAA7BD63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccab4feeaaa7bd63(regime);
                    bencher.iter(|| rust_ccab4feeaaa7bd63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCAB4FEEAAA7BD63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccab4feeaaa7bd63(regime);
                    bencher.iter(|| reference_ccab4feeaaa7bd63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9DECF400F66A27D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9decf400f66a27d(regime);
                    bencher.iter(|| rust_e9decf400f66a27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9DECF400F66A27D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9decf400f66a27d(regime);
                    bencher.iter(|| reference_e9decf400f66a27d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EC3C9F521430409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ec3c9f521430409(regime);
                    bencher.iter(|| rust_8ec3c9f521430409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EC3C9F521430409.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ec3c9f521430409(regime);
                    bencher.iter(|| reference_8ec3c9f521430409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82635F34C76BC052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82635f34c76bc052(regime);
                    bencher.iter(|| rust_82635f34c76bc052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82635F34C76BC052.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82635f34c76bc052(regime);
                    bencher.iter(|| reference_82635f34c76bc052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20FDF9545DE14083.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20fdf9545de14083(regime);
                    bencher.iter(|| rust_20fdf9545de14083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20FDF9545DE14083.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20fdf9545de14083(regime);
                    bencher.iter(|| reference_20fdf9545de14083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B540B58C9C8328BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b540b58c9c8328be(regime);
                    bencher.iter(|| rust_b540b58c9c8328be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B540B58C9C8328BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b540b58c9c8328be(regime);
                    bencher.iter(|| reference_b540b58c9c8328be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E4E461BE652547C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e4e461be652547c(regime);
                    bencher.iter(|| rust_4e4e461be652547c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E4E461BE652547C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e4e461be652547c(regime);
                    bencher.iter(|| reference_4e4e461be652547c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D768003DA15C0B42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d768003da15c0b42(regime);
                    bencher.iter(|| rust_d768003da15c0b42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D768003DA15C0B42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d768003da15c0b42(regime);
                    bencher.iter(|| reference_d768003da15c0b42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D233717EEE0BFA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d233717eee0bfa2(regime);
                    bencher.iter(|| rust_6d233717eee0bfa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D233717EEE0BFA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d233717eee0bfa2(regime);
                    bencher.iter(|| reference_6d233717eee0bfa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C608FE83C0E6B3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c608fe83c0e6b3c(regime);
                    bencher.iter(|| rust_2c608fe83c0e6b3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C608FE83C0E6B3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c608fe83c0e6b3c(regime);
                    bencher.iter(|| reference_2c608fe83c0e6b3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C3DCB18495A8C8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c3dcb18495a8c8c(regime);
                    bencher.iter(|| rust_9c3dcb18495a8c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C3DCB18495A8C8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c3dcb18495a8c8c(regime);
                    bencher.iter(|| reference_9c3dcb18495a8c8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7308817E30C0181.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7308817e30c0181(regime);
                    bencher.iter(|| rust_e7308817e30c0181(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7308817E30C0181.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7308817e30c0181(regime);
                    bencher.iter(|| reference_e7308817e30c0181(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21A0AAECEB26D1FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21a0aaeceb26d1ff(regime);
                    bencher.iter(|| rust_21a0aaeceb26d1ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21A0AAECEB26D1FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21a0aaeceb26d1ff(regime);
                    bencher.iter(|| reference_21a0aaeceb26d1ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2502BCEA996D9EB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2502bcea996d9eb4(regime);
                    bencher.iter(|| rust_2502bcea996d9eb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2502BCEA996D9EB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2502bcea996d9eb4(regime);
                    bencher.iter(|| reference_2502bcea996d9eb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FB1B628B7CACF0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fb1b628b7cacf0c(regime);
                    bencher.iter(|| rust_9fb1b628b7cacf0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FB1B628B7CACF0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fb1b628b7cacf0c(regime);
                    bencher.iter(|| reference_9fb1b628b7cacf0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8A55F1352FEEB4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8a55f1352feeb4e(regime);
                    bencher.iter(|| rust_d8a55f1352feeb4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8A55F1352FEEB4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8a55f1352feeb4e(regime);
                    bencher.iter(|| reference_d8a55f1352feeb4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF675935500AA7EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff675935500aa7ea(regime);
                    bencher.iter(|| rust_ff675935500aa7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF675935500AA7EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff675935500aa7ea(regime);
                    bencher.iter(|| reference_ff675935500aa7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1993E51E24BD4F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1993e51e24bd4f5(regime);
                    bencher.iter(|| rust_b1993e51e24bd4f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1993E51E24BD4F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1993e51e24bd4f5(regime);
                    bencher.iter(|| reference_b1993e51e24bd4f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08E069538776A9BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08e069538776a9ba(regime);
                    bencher.iter(|| rust_08e069538776a9ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08E069538776A9BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08e069538776a9ba(regime);
                    bencher.iter(|| reference_08e069538776a9ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5F6B80968D15C15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5f6b80968d15c15(regime);
                    bencher.iter(|| rust_f5f6b80968d15c15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5F6B80968D15C15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5f6b80968d15c15(regime);
                    bencher.iter(|| reference_f5f6b80968d15c15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00BA7D817683BAD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00ba7d817683bad4(regime);
                    bencher.iter(|| rust_00ba7d817683bad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00BA7D817683BAD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00ba7d817683bad4(regime);
                    bencher.iter(|| reference_00ba7d817683bad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EFC0E93B38A1318.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5efc0e93b38a1318(regime);
                    bencher.iter(|| rust_5efc0e93b38a1318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EFC0E93B38A1318.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5efc0e93b38a1318(regime);
                    bencher.iter(|| reference_5efc0e93b38a1318(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75F92110D272E894.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75f92110d272e894(regime);
                    bencher.iter(|| rust_75f92110d272e894(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75F92110D272E894.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75f92110d272e894(regime);
                    bencher.iter(|| reference_75f92110d272e894(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC136B6385A752FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc136b6385a752fa(regime);
                    bencher.iter(|| rust_cc136b6385a752fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC136B6385A752FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc136b6385a752fa(regime);
                    bencher.iter(|| reference_cc136b6385a752fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6884D21D3525279.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6884d21d3525279(regime);
                    bencher.iter(|| rust_e6884d21d3525279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6884D21D3525279.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6884d21d3525279(regime);
                    bencher.iter(|| reference_e6884d21d3525279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC44B5DD6557EBD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc44b5dd6557ebd5(regime);
                    bencher.iter(|| rust_fc44b5dd6557ebd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC44B5DD6557EBD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc44b5dd6557ebd5(regime);
                    bencher.iter(|| reference_fc44b5dd6557ebd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E65D95CFEA8C9425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e65d95cfea8c9425(regime);
                    bencher.iter(|| rust_e65d95cfea8c9425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E65D95CFEA8C9425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e65d95cfea8c9425(regime);
                    bencher.iter(|| reference_e65d95cfea8c9425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6E4296411B03DAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6e4296411b03dac(regime);
                    bencher.iter(|| rust_e6e4296411b03dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6E4296411B03DAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6e4296411b03dac(regime);
                    bencher.iter(|| reference_e6e4296411b03dac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFAFFDFAB9B6AF8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfaffdfab9b6af8e(regime);
                    bencher.iter(|| rust_dfaffdfab9b6af8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFAFFDFAB9B6AF8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfaffdfab9b6af8e(regime);
                    bencher.iter(|| reference_dfaffdfab9b6af8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0079C02EBA69918A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0079c02eba69918a(regime);
                    bencher.iter(|| rust_0079c02eba69918a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0079C02EBA69918A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0079c02eba69918a(regime);
                    bencher.iter(|| reference_0079c02eba69918a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_387DCC45204302A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_387dcc45204302a0(regime);
                    bencher.iter(|| rust_387dcc45204302a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_387DCC45204302A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_387dcc45204302a0(regime);
                    bencher.iter(|| reference_387dcc45204302a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A6655689A36B38B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a6655689a36b38b(regime);
                    bencher.iter(|| rust_5a6655689a36b38b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A6655689A36B38B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a6655689a36b38b(regime);
                    bencher.iter(|| reference_5a6655689a36b38b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CCAB4FEEAAA7BD63 , REFERENCE_CCAB4FEEAAA7BD63 , RUST_E9DECF400F66A27D , REFERENCE_E9DECF400F66A27D , RUST_8EC3C9F521430409 , REFERENCE_8EC3C9F521430409 , RUST_82635F34C76BC052 , REFERENCE_82635F34C76BC052 , RUST_20FDF9545DE14083 , REFERENCE_20FDF9545DE14083 , RUST_B540B58C9C8328BE , REFERENCE_B540B58C9C8328BE , RUST_4E4E461BE652547C , REFERENCE_4E4E461BE652547C , RUST_D768003DA15C0B42 , REFERENCE_D768003DA15C0B42 , RUST_6D233717EEE0BFA2 , REFERENCE_6D233717EEE0BFA2 , RUST_2C608FE83C0E6B3C , REFERENCE_2C608FE83C0E6B3C , RUST_9C3DCB18495A8C8C , REFERENCE_9C3DCB18495A8C8C , RUST_E7308817E30C0181 , REFERENCE_E7308817E30C0181 , RUST_21A0AAECEB26D1FF , REFERENCE_21A0AAECEB26D1FF , RUST_2502BCEA996D9EB4 , REFERENCE_2502BCEA996D9EB4 , RUST_9FB1B628B7CACF0C , REFERENCE_9FB1B628B7CACF0C , RUST_D8A55F1352FEEB4E , REFERENCE_D8A55F1352FEEB4E , RUST_FF675935500AA7EA , REFERENCE_FF675935500AA7EA , RUST_B1993E51E24BD4F5 , REFERENCE_B1993E51E24BD4F5 , RUST_08E069538776A9BA , REFERENCE_08E069538776A9BA , RUST_F5F6B80968D15C15 , REFERENCE_F5F6B80968D15C15 , RUST_00BA7D817683BAD4 , REFERENCE_00BA7D817683BAD4 , RUST_5EFC0E93B38A1318 , REFERENCE_5EFC0E93B38A1318 , RUST_75F92110D272E894 , REFERENCE_75F92110D272E894 , RUST_CC136B6385A752FA , REFERENCE_CC136B6385A752FA , RUST_E6884D21D3525279 , REFERENCE_E6884D21D3525279 , RUST_FC44B5DD6557EBD5 , REFERENCE_FC44B5DD6557EBD5 , RUST_E65D95CFEA8C9425 , REFERENCE_E65D95CFEA8C9425 , RUST_E6E4296411B03DAC , REFERENCE_E6E4296411B03DAC , RUST_DFAFFDFAB9B6AF8E , REFERENCE_DFAFFDFAB9B6AF8E , RUST_0079C02EBA69918A , REFERENCE_0079C02EBA69918A , RUST_387DCC45204302A0 , REFERENCE_387DCC45204302A0 , RUST_5A6655689A36B38B , REFERENCE_5A6655689A36B38B] , } , } ,);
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
